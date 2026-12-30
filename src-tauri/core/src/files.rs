//! File and PDF tools. Every tool writes new files and leaves the sources alone,
//! except renaming, which is previewed first and can be undone.

use crate::{db::{file_hash, unique_path}, Error, Result};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

fn stop(cancel: &AtomicBool) -> Result<()> { if cancel.load(Ordering::Relaxed) { Err(Error::new("cancelled", "Cancelled.")) } else { Ok(()) } }

fn walk(dir: &Path, out: &mut Vec<(PathBuf, u64)>, skipped: &mut usize, cancel: &AtomicBool) -> Result<()> {
    stop(cancel)?;
    let Ok(entries) = std::fs::read_dir(dir) else { *skipped += 1; return Ok(()) };
    for e in entries.flatten() {
        let Ok(t) = e.file_type() else { *skipped += 1; continue };
        // Links and junctions are not followed: they can lead outside or in circles.
        if t.is_symlink() { continue; }
        if t.is_dir() { walk(&e.path(), out, skipped, cancel)?; } else if let Ok(m) = e.metadata() { out.push((e.path(), m.len())); }
        if out.len() > 500_000 { return Err(Error::invalid("This folder has more than 500,000 files. Choose a smaller folder.")); }
    }
    Ok(())
}

/// Files with identical contents. Sizes are compared first, so few files are read.
pub fn duplicates(dir: &Path, cancel: &AtomicBool) -> Result<Value> {
    if !dir.is_dir() { return Err(Error::new("file", "The folder was not found.")); }
    let (mut files, mut skipped) = (vec![], 0);
    walk(dir, &mut files, &mut skipped, cancel)?;
    let total = files.len();
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for (p, s) in files { if s > 0 { by_size.entry(s).or_default().push(p); } }
    let mut groups = vec![];
    for (size, paths) in by_size.into_iter().filter(|(_, p)| p.len() > 1) {
        let mut same: HashMap<String, Vec<String>> = HashMap::new();
        for p in paths {
            stop(cancel)?;
            match file_hash(&p) { Ok(h) => same.entry(h).or_default().push(p.to_string_lossy().into()), Err(_) => skipped += 1 }
        }
        groups.extend(same.into_values().filter(|v| v.len() > 1).map(|mut v| { v.sort(); (size, v) }));
    }
    groups.sort_by_key(|(s, v)| std::cmp::Reverse(s * (v.len() as u64 - 1)));
    let wasted: u64 = groups.iter().map(|(s, v)| s * (v.len() as u64 - 1)).sum();
    Ok(json!({"files": total, "skipped": skipped, "wasted": wasted, "groups": groups.iter().take(300).map(|(s, v)| json!({"size": s, "paths": v})).collect::<Vec<_>>(), "group_count": groups.len()}))
}

/// Moves files to the Windows Recycle Bin. The interface asks first.
pub fn recycle(paths: &[String]) -> Result<()> {
    trash::delete_all(paths).map_err(|e| Error::new("file", format!("Windows could not move the files to the Recycle Bin: {e}")))
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub struct Rename { pub find: String, pub replace: String, pub prefix: String, pub suffix: String, pub number: bool, pub start: u32, pub lowercase: bool }

pub fn rename_plan(paths: &[String], r: &Rename) -> Result<Vec<Value>> {
    let sources: HashSet<String> = paths.iter().map(|p| p.to_lowercase()).collect();
    let mut seen = HashSet::new();
    let width = (r.start as usize + paths.len()).to_string().len().max(2);
    paths.iter().enumerate().map(|(i, p)| {
        let path = Path::new(p);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        let mut s = if r.find.is_empty() { stem } else { stem.replace(&r.find, &r.replace) };
        s = format!("{}{s}{}", r.prefix, r.suffix);
        if r.number { s += &format!(" {:0width$}", r.start as usize + i); }
        if r.lowercase { s = s.to_lowercase(); }
        let name = format!("{}{ext}", s.trim());
        let to = path.with_file_name(&name);
        let key = to.to_string_lossy().to_lowercase();
        let device = ["con", "prn", "aux", "nul"].contains(&s.trim().to_lowercase().as_str());
        let problem = if s.trim().is_empty() || device || name.chars().any(|c| r#"\/:*?"<>|"#.contains(c) || c.is_control()) || name.ends_with('.') { Some("This name is not allowed in Windows") }
            else if !seen.insert(key.clone()) { Some("Two files would get this name") }
            else if to.exists() && !sources.contains(&key) { Some("A file with this name already exists") } else { None };
        Ok(json!({"from": p, "to": to.to_string_lossy(), "name": name, "changed": to != path, "problem": problem}))
    }).collect()
}

/// Renames in two steps, so files can swap names, and undoes all if one fails.
pub fn rename_apply(pairs: &[(String, String)]) -> Result<()> {
    let tag = crate::db::new_id();
    let temp = |i: usize, p: &str| Path::new(p).with_file_name(format!(".everpane-{tag}-{i}"));
    let mut done: Vec<(PathBuf, PathBuf)> = vec![];
    let mut step = |a: PathBuf, b: PathBuf| -> Result<()> {
        if b.exists() { return Err(Error::new("file", format!("\"{}\" already exists.", b.display()))); }
        std::fs::rename(&a, &b)?;
        done.push((a, b));
        Ok(())
    };
    let run = (|| {
        for (i, (a, _)) in pairs.iter().enumerate() { step(a.into(), temp(i, a))?; }
        for (i, (a, b)) in pairs.iter().enumerate() { step(temp(i, a), b.into())?; }
        Ok(())
    })();
    if run.is_err() { for (a, b) in done.iter().rev() { let _ = std::fs::rename(b, a); } }
    run
}

/// Writes to a temporary name first; an unfinished result never looks finished.
pub(crate) fn finish(dest: &Path, make: impl FnOnce(&Path) -> Result<()>) -> Result<PathBuf> {
    let dest = unique_path(dest);
    let part = dest.with_extension("everpane-part");
    if let Err(e) = make(&part).and_then(|_| Ok(std::fs::rename(&part, &dest)?)) { let _ = std::fs::remove_file(&part); return Err(e); }
    Ok(dest)
}
fn zip_error(e: zip::result::ZipError) -> Error {
    match e { zip::result::ZipError::Io(e) => e.into(), zip::result::ZipError::UnsupportedArchive(m) if m.contains("assword") => Error::new("password", "This ZIP file has a password. Everpane cannot open it."), _ => Error::new("damaged", "This ZIP file is damaged or not supported.") }
}

pub fn zip_create(paths: &[String], dest: &Path, cancel: &AtomicBool) -> Result<PathBuf> {
    finish(dest, |part| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(part)?);
        let mut names = HashSet::new();
        for p in paths.iter().map(Path::new) {
            let mut files = vec![];
            if p.is_dir() { walk(p, &mut files, &mut 0, cancel)?; } else { files.push((p.to_path_buf(), std::fs::metadata(p)?.len())); }
            for (f, size) in files {
                stop(cancel)?;
                let mut name = f.strip_prefix(p.parent().unwrap_or(p)).unwrap_or(&f).to_string_lossy().replace('\\', "/");
                let mut n = 2;
                while !names.insert(name.to_lowercase()) { name = format!("{n} {name}"); n += 1; }
                z.start_file(name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(size > u32::MAX as u64)).map_err(zip_error)?;
                std::io::copy(&mut std::fs::File::open(&f)?, &mut z)?;
            }
        }
        z.finish().map_err(zip_error)?;
        Ok(())
    })
}

/// Extracts into a new folder. Entries that point outside it are refused, and
/// an unusually large result stops the work.
pub fn zip_extract(file: &Path, parent: &Path, cancel: &AtomicBool) -> Result<Value> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(file)?).map_err(zip_error)?;
    let limit = (std::fs::metadata(file)?.len() * 200).clamp(200 << 20, 20 << 30);
    let dir = unique_path(&parent.join(file.file_stem().unwrap_or_default()));
    std::fs::create_dir(&dir)?;
    let mut run = || -> Result<usize> {
        let (mut total, mut count) = (0u64, 0);
        for i in 0..z.len() {
            stop(cancel)?;
            let mut e = z.by_index(i).map_err(zip_error)?;
            let rel = e.enclosed_name().ok_or_else(|| Error::new("unsafe", "This ZIP file tries to write outside its folder. Nothing was extracted."))?;
            if e.is_symlink() { return Err(Error::new("unsafe", "This ZIP file contains links. Nothing was extracted.")); }
            let to = dir.join(rel);
            if e.is_dir() { std::fs::create_dir_all(&to)?; continue; }
            if let Some(p) = to.parent() { std::fs::create_dir_all(p)?; }
            if to.exists() { return Err(Error::new("unsafe", "This ZIP file contains the same name twice. Nothing was extracted.")); }
            let left = limit - total;
            let n = std::io::copy(&mut std::io::Read::take(&mut e, left + 1), &mut std::fs::File::create(&to)?)?;
            if n > left { return Err(Error::new("unsafe", "The contents are unusually large, so extraction was stopped.")); }
            total += n;
            count += 1;
        }
        Ok(count)
    };
    match run() {
        Ok(n) => Ok(json!({"path": dir.to_string_lossy(), "files": n})),
        Err(e) => { let _ = std::fs::remove_dir_all(&dir); Err(e) } // only the folder made above
    }
}

// ---- PDF ------------------------------------------------------------------

pub(crate) fn pdf_error(e: lopdf::Error) -> Error { match e { lopdf::Error::IO(e) => e.into(), _ => Error::new("damaged", "This PDF is damaged or uses something Everpane cannot read.") } }
pub(crate) fn open_pdf(path: &Path) -> Result<Document> {
    let d = Document::load(path).map_err(pdf_error)?;
    if d.is_encrypted() { return Err(Error::new("password", "This PDF has a password. Save a copy without it first, under PDF password.")); }
    Ok(d)
}
pub fn pdf_info(path: &Path) -> Result<Value> {
    let d = open_pdf(path)?;
    Ok(json!({"path": path.to_string_lossy(), "name": path.file_name().unwrap_or_default().to_string_lossy(), "pages": d.get_pages().len(), "size": std::fs::metadata(path)?.len()}))
}

/// "1-3, 7, 9-" becomes page numbers in the order written.
pub fn parse_pages(s: &str, count: u32) -> Result<Vec<u32>> {
    let bad = |p: &str| Error::invalid(format!("\"{}\" is not a valid page range. This PDF has {count} pages.", p.trim()));
    let mut out = vec![];
    for p in s.split(',').filter(|p| !p.trim().is_empty()) {
        let (a, b) = match p.split_once('-') {
            Some((a, b)) => (if a.trim().is_empty() { 1 } else { a.trim().parse().map_err(|_| bad(p))? }, if b.trim().is_empty() { count } else { b.trim().parse().map_err(|_| bad(p))? }),
            None => { let n: u32 = p.trim().parse().map_err(|_| bad(p))?; (n, n) }
        };
        if a < 1 || b < 1 || a > count || b > count { return Err(bad(p)); }
        if a <= b { out.extend(a..=b) } else { out.extend((b..=a).rev()) }
    }
    if out.is_empty() { return Err(Error::invalid("Choose at least one page.")); }
    Ok(out)
}

/// Settings a page may inherit must be written on the page before it moves.
pub(crate) fn page_with_inherited(d: &Document, id: ObjectId) -> Result<lopdf::Dictionary> {
    let mut page = d.get_dictionary(id).map_err(pdf_error)?.clone();
    for key in [&b"Resources"[..], b"MediaBox", b"CropBox", b"Rotate"] {
        let (mut at, mut depth) = (page.get(b"Parent").ok().and_then(|p| p.as_reference().ok()), 0);
        while !page.has(key) && depth < 50 {
            let Some(parent) = at.and_then(|p| d.get_dictionary(p).ok()) else { break };
            if let Ok(v) = parent.get(key) { page.set(key, v.clone()); }
            at = parent.get(b"Parent").ok().and_then(|p| p.as_reference().ok());
            depth += 1;
        }
    }
    Ok(page)
}

/// Builds one PDF from pages of several files, in the given order.
/// Each part: file, page numbers (None = all) and an extra turn in degrees.
pub fn pdf_build(parts: &[(PathBuf, Option<String>, i64)], dest: &Path, cancel: &AtomicBool) -> Result<PathBuf> {
    let mut out = Document::with_version("1.7");
    let pages_id = out.new_object_id();
    let mut kids: Vec<Object> = vec![];
    for (path, ranges, turn) in parts {
        stop(cancel)?;
        let mut d = open_pdf(path)?;
        d.renumber_objects_with(out.max_id + 1);
        let pages: BTreeMap<u32, ObjectId> = d.get_pages();
        let wanted = match ranges { Some(r) if !r.trim().is_empty() => parse_pages(r, pages.len() as u32)?, _ => pages.keys().copied().collect() };
        out.max_id = d.max_id;
        let mut used = HashSet::new();
        for n in wanted {
            let id = pages[&n];
            let mut page = page_with_inherited(&d, id)?;
            page.set("Parent", pages_id);
            if turn % 360 != 0 {
                let now = page.get(b"Rotate").ok().and_then(|r| r.as_i64().ok()).unwrap_or(0);
                page.set("Rotate", (now + turn).rem_euclid(360));
            }
            // A page used twice needs its own object.
            let new_id = if used.insert(id) { id } else { out.new_object_id() };
            out.objects.insert(new_id, page.into());
            kids.push(new_id.into());
        }
        let old_pages: HashSet<ObjectId> = pages.values().copied().collect();
        for (id, o) in d.objects {
            let kind = o.as_dict().ok().and_then(|x| x.get(b"Type").ok()).and_then(|t| t.as_name().ok()).unwrap_or_default();
            if !old_pages.contains(&id) && kind != b"Catalog" && kind != b"Pages" { out.objects.insert(id, o); }
        }
    }
    save_pdf(out, pages_id, kids, dest)
}

fn save_pdf(mut out: Document, pages_id: ObjectId, kids: Vec<Object>, dest: &Path) -> Result<PathBuf> {
    let count = kids.len() as i64;
    out.objects.insert(pages_id, dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }.into());
    let root = out.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    out.trailer.set("Root", root);
    out.prune_objects();
    out.compress();
    finish(dest, |p| { let mut f = std::fs::File::create(p)?; out.save_to(&mut f)?; f.flush()?; Ok(()) })
}

/// One picture per page. A4 with a margin, or the picture's own size.
pub fn images_to_pdf(images: &[String], a4: bool, dest: &Path, cancel: &AtomicBool) -> Result<PathBuf> {
    let mut out = Document::with_version("1.7");
    let pages_id = out.new_object_id();
    let mut kids = vec![];
    for i in images {
        // The picture is stored as JPG inside the PDF, with camera rotation applied.
        let (bytes, o) = crate::image::render(Path::new(i), &crate::image::Recipe { format: Some("jpg".into()), quality: 90, ..Default::default() }, cancel)?;
        let img = out.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => o.width as i64, "Height" => o.height as i64, "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8, "Filter" => "DCTDecode" }, bytes).with_compression(false));
        let (w, h) = (o.width as f64, o.height as f64);
        let (pw, ph) = if !a4 { (w * 0.75, h * 0.75) } else if w > h { (842.0, 595.0) } else { (595.0, 842.0) };
        let margin = if a4 { 28.0 } else { 0.0 };
        let s = ((pw - 2.0 * margin) / w).min((ph - 2.0 * margin) / h);
        let (iw, ih) = (w * s, h * s);
        let content = out.add_object(Stream::new(dictionary! {}, format!("q {iw:.2} 0 0 {ih:.2} {:.2} {:.2} cm /I Do Q", (pw - iw) / 2.0, (ph - ih) / 2.0).into_bytes()));
        kids.push(out.add_object(dictionary! { "Type" => "Page", "Parent" => pages_id, "MediaBox" => vec![0.into(), 0.into(), Object::Real(pw), Object::Real(ph)], "Contents" => content, "Resources" => dictionary! { "XObject" => dictionary! { "I" => img } } }).into());
    }
    if kids.is_empty() { return Err(Error::invalid("Add at least one picture.")); }
    save_pdf(out, pages_id, kids, dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn no() -> AtomicBool { AtomicBool::new(false) }
    fn pdf(dir: &Path, name: &str, n: usize) -> PathBuf {
        let mut d = Document::with_version("1.5");
        let pages = d.new_object_id();
        let kids: Vec<Object> = (0..n).map(|i| {
            let c = d.add_object(Stream::new(dictionary! {}, format!("% {name} page {}", i + 1).into_bytes()));
            d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => c }).into()
        }).collect();
        // MediaBox is inherited here on purpose.
        d.objects.insert(pages, dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => n as i64, "MediaBox" => vec![0.into(), 0.into(), 300.into(), 400.into()] }.into());
        let root = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", root);
        let p = dir.join(name);
        d.save(&p).unwrap();
        p
    }
    fn texts(p: &Path) -> Vec<String> {
        let d = Document::load(p).unwrap();
        d.get_pages().values().map(|id| { assert!(d.get_dictionary(*id).unwrap().has(b"MediaBox")); String::from_utf8(d.get_page_content(*id)).unwrap().trim().trim_start_matches("% ").to_string() }).collect()
    }

    #[test]
    fn pdf_merge_pick_reorder_and_turn() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (pdf(t.path(), "a.pdf", 3), pdf(t.path(), "b.pdf", 2));
        let dest = t.path().join("out.pdf");
        let m = pdf_build(&[(a.clone(), None, 0), (b.clone(), None, 0)], &dest, &no()).unwrap();
        assert_eq!(texts(&m), ["a.pdf page 1", "a.pdf page 2", "a.pdf page 3", "b.pdf page 1", "b.pdf page 2"]);
        let m = pdf_build(&[(a.clone(), Some("3,1-2,1".into()), 90), (b, Some("2".into()), 0)], &dest, &no()).unwrap();
        assert_eq!(m.file_name().unwrap(), "out (2).pdf");
        assert_eq!(texts(&m), ["a.pdf page 3", "a.pdf page 1", "a.pdf page 2", "a.pdf page 1", "b.pdf page 2"]);
        let d = Document::load(&m).unwrap();
        assert_eq!(d.get_dictionary(d.get_pages()[&1]).unwrap().get(b"Rotate").unwrap().as_i64().unwrap(), 90);
        assert!(pdf_build(&[(a, Some("9".into()), 0)], &dest, &no()).is_err());
        assert_eq!(parse_pages("-2, 5-", 6).unwrap(), [1, 2, 5, 6]);
        assert!(parse_pages("x", 5).is_err() && parse_pages("0", 5).is_err() && parse_pages("", 5).is_err());
        let bad = t.path().join("bad.pdf");
        std::fs::write(&bad, "not a pdf").unwrap();
        assert!(pdf_info(&bad).is_err());
    }

    #[test]
    fn pictures_become_pages() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("x.png");
        image::RgbImage::from_pixel(200, 100, image::Rgb([10, 200, 30])).save(&p).unwrap();
        let s = p.to_string_lossy().to_string();
        let o = images_to_pdf(&[s.clone(), s], true, &t.path().join("p.pdf"), &no()).unwrap();
        assert_eq!(pdf_info(&o).unwrap()["pages"], 2);
    }

    #[test]
    fn zip_round_trip_and_safety() {
        let t = tempfile::tempdir().unwrap();
        let src = t.path().join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("sub/ü.txt"), "hello").unwrap();
        std::fs::write(src.join("a.txt"), "world").unwrap();
        let z = zip_create(&[src.to_string_lossy().into()], &t.path().join("x.zip"), &no()).unwrap();
        let r = zip_extract(&z, t.path(), &no()).unwrap();
        assert_eq!((r["files"].as_i64(), std::fs::read_to_string(Path::new(r["path"].as_str().unwrap()).join("src/sub/ü.txt")).unwrap().as_str()), (Some(2), "hello"));
        let evil = t.path().join("evil.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&evil).unwrap());
        w.start_file("ok.txt", zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(b"x").unwrap();
        w.start_file("../../escaped.txt", zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(b"x").unwrap();
        w.finish().unwrap();
        assert_eq!(zip_extract(&evil, t.path(), &no()).unwrap_err().code, "unsafe");
        assert!(!t.path().join("evil").exists() && !t.path().parent().unwrap().join("escaped.txt").exists());
    }

    #[test]
    fn duplicates_and_renaming() {
        let t = tempfile::tempdir().unwrap();
        let f = |n: &str, c: &str| { let p = t.path().join(n); std::fs::write(&p, c).unwrap(); p.to_string_lossy().to_string() };
        let (a, b, c) = (f("a.txt", "same"), f("b.txt", "same"), f("c.txt", "diff"));
        let d = duplicates(t.path(), &no()).unwrap();
        assert_eq!((d["group_count"].as_i64(), d["wasted"].as_i64()), (Some(1), Some(4)));
        let plan = rename_plan(&[a.clone(), b.clone()], &Rename { find: "a".into(), replace: "c".into(), ..Default::default() }).unwrap();
        assert!(plan[0]["problem"].is_string() && plan[1]["problem"].is_null());
        assert!(rename_plan(&[a.clone()], &Rename { prefix: "x?".into(), ..Default::default() }).unwrap()[0]["problem"].is_string());
        // Names can be exchanged, and a failure restores everything.
        rename_apply(&[(a.clone(), b.clone()), (b.clone(), a.clone())]).unwrap();
        assert!(rename_apply(&[(a.clone(), t.path().join("n.txt").to_string_lossy().into()), (b.clone(), c)]).is_err());
        assert!(Path::new(&a).exists() && Path::new(&b).exists());
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 3);
    }
}

//! Smaller PDF files, and PDF files with a password. The original is never changed: every
//! result is a new file, and it is opened again before it is saved. A password is used
//! once and kept nowhere.

use crate::{files::{finish, open_pdf, page_with_inherited, pdf_error}, Error, Result};
use image::{ColorType, DynamicImage, ImageFormat};
use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::{Dictionary, Document, EncryptionState, EncryptionVersion, LoadOptions, Object, ObjectId, Permissions, Stream, StringFormat};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Quality of the pictures, and how many dots per inch they keep on a full page.
const STEPS: [(u8, f64); 13] = [(85, 220.0), (82, 200.0), (78, 180.0), (74, 165.0), (70, 150.0), (65, 137.0), (60, 125.0), (55, 112.0), (50, 100.0), (45, 92.0), (40, 85.0), (35, 78.0), (30, 72.0)];
/// The steps behind the three choices: best quality, balanced, smallest.
const LEVELS: [usize; 3] = [0, 4, 8];

fn stop(cancel: &AtomicBool) -> Result<()> { if cancel.load(Ordering::Relaxed) { Err(Error::new("cancelled", "Cancelled.")) } else { Ok(()) } }

/// The same folder or another one, and a name that says what happened.
fn beside(path: &Path, dir: Option<&Path>, word: &str) -> PathBuf {
    let name = format!("{} {word}.pdf", path.file_stem().unwrap_or_default().to_string_lossy());
    dir.or(path.parent()).unwrap_or(Path::new("")).join(name)
}

fn signed(d: &Document) -> bool {
    d.objects.values().any(|o| o.as_dict().is_ok_and(|x| x.get(b"ByteRange").is_ok() && x.get(b"Contents").is_ok()))
}

/// What can be done with this file.
pub fn look(path: &Path) -> Result<Value> {
    let d = Document::load(path).map_err(pdf_error)?;
    let locked = d.is_encrypted();
    Ok(json!({
        "path": path.to_string_lossy(), "name": path.file_name().unwrap_or_default().to_string_lossy(), "size": std::fs::metadata(path)?.len(),
        "pages": if locked { Value::Null } else { json!(d.get_pages().len()) }, "locked": locked,
        // Opens without a password, but its author limited printing, copying or changing.
        "limited": !locked && d.was_encrypted(), "signed": !locked && signed(&d),
    }))
}

// ---- smaller ----------------------------------------------------------------

struct Picture { id: ObjectId, size: usize, colours: u8 }

/// Colours per dot, for the colour spaces that a JPG can stand for.
fn colours(d: &Document, space: Option<&Object>) -> Option<u8> {
    let (_, o) = d.dereference(space?).ok()?;
    let name = |o: &Object| match o.as_name().ok()? { b"DeviceRGB" | b"CalRGB" => Some(3), b"DeviceGray" | b"CalGray" => Some(1), _ => None };
    if let Some(n) = name(o) { return Some(n); }
    let a = o.as_array().ok()?;
    let first = d.dereference(a.first()?).ok()?.1;
    if first.as_name().ok()? != b"ICCBased" { return name(first); }
    match d.dereference(a.get(1)?).ok()?.1.as_stream().ok()?.dict.get(b"N").ok()?.as_i64().ok()? { 3 => Some(3), 1 => Some(1), _ => None }
}

fn number(d: &Document, x: &Dictionary, key: &[u8]) -> Option<i64> { d.dereference(x.get(key).ok()?).ok()?.1.as_i64().ok() }

/// How the bytes of a picture are packed. Only the two common ways are touched.
fn is_jpeg(x: &Dictionary) -> Option<bool> {
    let f = x.get(b"Filter").ok()?;
    let one = match f { Object::Array(a) if a.len() == 1 => a[0].as_name().ok()?, Object::Name(n) => n, _ => return None };
    match one { b"DCTDecode" => Some(true), b"FlateDecode" => Some(false), _ => None }
}

/// Pictures that can be made smaller without changing what they mean. Masks, black and
/// white scans, printing colours and rare formats stay exactly as they are.
fn pictures(d: &Document) -> Vec<Picture> {
    let masks: HashSet<ObjectId> = d.objects.values().filter_map(|o| o.as_stream().ok()).flat_map(|s| [&b"SMask"[..], b"Mask"].into_iter().filter_map(|k| s.dict.get(k).ok()?.as_reference().ok())).collect();
    d.objects.iter().filter_map(|(id, o)| {
        let s = o.as_stream().ok()?;
        let x = &s.dict;
        if x.get(b"Subtype").ok()?.as_name().ok()? != b"Image" || masks.contains(id) || x.has(b"Decode") || x.has(b"Matte") || x.has(b"Alternates") { return None; }
        if x.get(b"ImageMask").ok().and_then(|m| m.as_bool().ok()) == Some(true) || matches!(x.get(b"Mask"), Ok(Object::Array(_))) { return None; }
        if number(d, x, b"BitsPerComponent").unwrap_or(8) != 8 || s.content.len() < 4_000 { return None; }
        if is_jpeg(x)? && x.has(b"DecodeParms") { return None; }
        let (w, h) = (number(d, x, b"Width")?, number(d, x, b"Height")?);
        if w < 32 || h < 32 || w * h > 120_000_000 { return None; }
        Some(Picture { id: *id, size: s.content.len(), colours: colours(d, x.get(b"ColorSpace").ok())? })
    }).collect()
}

/// The picture again, with fewer dots and a lower quality. None if that saves too little.
fn lighter(d: &Document, p: &Picture, (quality, dpi): (u8, f64), page: f64) -> Option<Stream> {
    let s = d.get_object(p.id).ok()?.as_stream().ok()?;
    let (w, h) = (number(d, &s.dict, b"Width")? as u32, number(d, &s.dict, b"Height")? as u32);
    let jpeg = is_jpeg(&s.dict)?;
    let img = if jpeg {
        image::load_from_memory_with_format(&s.content, ImageFormat::Jpeg).ok()?
    } else {
        let want = w as usize * h as usize * p.colours as usize;
        let mut raw = s.decompressed_content_with_limit(want + 1_024).ok()?;
        if raw.len() < want { return None; }
        raw.truncate(want);
        if p.colours == 3 { DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, raw)?) } else { DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, raw)?) }
    };
    // Something the file does not say honestly is left alone.
    if (img.width(), img.height()) != (w, h) || img.color() != if p.colours == 3 { ColorType::Rgb8 } else { ColorType::L8 } { return None; }
    // A picture is never larger than its page, so this many dots are enough.
    let (most, long) = (dpi * page, w.max(h) as f64);
    let img = if long > most * 1.15 { crate::image::scaled(&img, ((w as f64 * most / long).round() as u32).max(1), ((h as f64 * most / long).round() as u32).max(1)).ok()? } else { img };
    let (w, h) = (img.width(), img.height());
    if w > 65_535 || h > 65_535 { return None; }
    let mut out = vec![];
    let mut e = jpeg_encoder::Encoder::new(&mut out, quality);
    e.set_optimized_huffman_tables(true);
    e.set_sampling_factor(if quality > 80 { jpeg_encoder::SamplingFactor::R_4_4_4 } else { jpeg_encoder::SamplingFactor::R_4_2_0 });
    e.encode(img.as_bytes(), w as u16, h as u16, if p.colours == 3 { jpeg_encoder::ColorType::Rgb } else { jpeg_encoder::ColorType::Luma }).ok()?;
    // Drawings and screenshots are stored without loss. They change only for a real gain.
    if out.len() as f64 > p.size as f64 * if jpeg { 0.92 } else { 0.6 } { return None; }
    let mut dict = s.dict.clone();
    dict.remove(b"DecodeParms");
    dict.set("Filter", "DCTDecode");
    dict.set("Width", w as i64);
    dict.set("Height", h as i64);
    dict.set("BitsPerComponent", 8);
    Some(Stream::new(dict, out).with_compression(false))
}

type Lighter = HashMap<ObjectId, Stream>;

fn all_lighter(d: &Document, list: &[Picture], step: (u8, f64), page: f64, cancel: &AtomicBool, tell: &(dyn Fn(usize, usize) + Sync)) -> Result<Lighter> {
    let (next, done, out) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(Lighter::new()));
    // A few at a time: fast enough, and the memory for whole scans stays small.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 4).min(list.len().max(1));
    std::thread::scope(|s| for _ in 0..threads {
        s.spawn(|| while let Some(p) = list.get(next.fetch_add(1, Ordering::Relaxed)) {
            if cancel.load(Ordering::Relaxed) { break; }
            if let Ok(Some(x)) = crate::api::guarded(|| Ok(lighter(d, p, step, page))) { out.lock().unwrap_or_else(|p| p.into_inner()).insert(p.id, x); }
            tell(done.fetch_add(1, Ordering::Relaxed) + 1, list.len());
        });
    });
    stop(cancel)?;
    Ok(out.into_inner().unwrap_or_else(|p| p.into_inner()))
}

fn written(d: &mut Document) -> Result<Vec<u8>> {
    d.prune_objects();
    d.compress();
    let mut v = vec![];
    d.save_modern(&mut v)?;
    Ok(v)
}

/// Nothing is saved that cannot be opened again with all its pages.
fn still_whole(bytes: &[u8], password: Option<&str>, pages: usize) -> Result<()> {
    let d = match password { Some(p) => Document::load_mem_with_options(bytes, LoadOptions::with_password(p)), None => Document::load_mem(bytes) };
    if d.is_ok_and(|d| !d.is_encrypted() && d.get_pages().len() == pages) { Ok(()) } else { Err(Error::new("pdf", "The new PDF did not pass its check, so nothing was saved. Your file is unchanged.")) }
}

/// Makes a smaller copy: `level` 0 to 2, or as small as `target` bytes with the best
/// quality that fits. Says honestly if the target was not reached, or nothing was gained.
pub fn shrink(path: &Path, level: usize, target: Option<u64>, dir: Option<&Path>, cancel: &AtomicBool, tell: &(dyn Fn(usize, usize) + Sync)) -> Result<Value> {
    let before = std::fs::metadata(path)?.len();
    if target.is_some_and(|t| before <= t) { return Ok(json!({"path": null, "before": before, "after": before, "why": "fits"})); }
    let mut d = open_pdf(path)?;
    let (pages, sign) = (d.get_pages(), signed(&d));
    let long = pages.values().filter_map(|id| page_with_inherited(&d, *id).ok()).filter_map(|p| {
        let b: Vec<f64> = d.dereference(p.get(b"MediaBox").ok()?).ok()?.1.as_array().ok()?.iter().filter_map(|n| d.dereference(n).ok()?.1.as_float().ok().map(f64::from)).collect();
        (b.len() == 4).then(|| (b[2] - b[0]).abs().max((b[3] - b[1]).abs()) / 72.0)
    }).fold(0.0, f64::max);
    let long = if long > 0.0 { long.clamp(4.0, 60.0) } else { 11.7 };
    let list = pictures(&d);
    let kept: usize = list.iter().map(|p| p.size).sum();
    stop(cancel)?;
    // Everything but the pictures weighs the same in every attempt.
    let rest = written(&mut d)?.len().saturating_sub(kept);
    let weight = |m: &Lighter| rest + list.iter().map(|p| m.get(&p.id).map_or(p.size, |s| s.content.len())).sum::<usize>();
    let run = |i: usize| all_lighter(&d, &list, STEPS[i], long, cancel, tell);
    let (step, new) = match target {
        None => { let i = LEVELS[level.min(2)]; (i, run(i)?) }
        Some(_) if list.is_empty() => (0, Lighter::new()),
        Some(t) => {
            let (mut low, mut high, mut best) = (0, STEPS.len() - 1, None);
            while low < high {
                let mid = (low + high) / 2;
                let m = run(mid)?;
                // A little room, because the last bytes are only known at the end.
                if (weight(&m) as f64) < t as f64 * 0.995 { high = mid; best = Some((mid, m)); } else { low = mid + 1; }
            }
            match best { Some((i, m)) if i == low => (i, m), _ => (low, run(low)?) }
        }
    };
    let changed = new.len();
    for (id, s) in new { d.objects.insert(id, s.into()); }
    let bytes = written(&mut d)?;
    let after = bytes.len() as u64;
    if after as f64 > before as f64 * 0.97 { return Ok(json!({"path": null, "before": before, "after": before, "why": "compact"})); }
    still_whole(&bytes, None, pages.len())?;
    stop(cancel)?;
    let saved = finish(&beside(path, dir, "smaller"), |p| Ok(std::fs::write(p, &bytes)?))?;
    Ok(json!({"path": saved.to_string_lossy(), "before": before, "after": after, "pictures": changed, "reached": target.is_none_or(|t| after <= t), "quality": if changed > 0 { json!(STEPS[step].0) } else { Value::Null }, "signed": sign}))
}

// ---- password ----------------------------------------------------------------

/// Saves a copy that opens only with this password (AES with 256 bits).
pub fn lock(path: &Path, password: &str, dir: Option<&Path>) -> Result<Value> {
    if password.trim().is_empty() { return Err(Error::invalid("Enter a password first.")); }
    if password.len() > 127 { return Err(Error::invalid("The password is too long. A PDF allows about 120 characters.")); }
    let mut d = open_pdf(path)?;
    if d.was_encrypted() { return Err(Error::new("limited", "The author of this PDF limited what can be done with it. Everpane leaves that as it is.")); }
    let (pages, sign) = (d.get_pages().len(), signed(&d));
    d.prune_objects();
    d.compress();
    if d.version.as_str() < "1.7" { d.version = "1.7".into(); }
    let random = || Sha256::digest([uuid::Uuid::new_v4().into_bytes(), uuid::Uuid::new_v4().into_bytes(), uuid::Uuid::new_v4().into_bytes()].concat()).to_vec();
    if !d.trailer.has(b"ID") { let id = Object::String(random()[..16].to_vec(), StringFormat::Hexadecimal); d.trailer.set("ID", vec![id.clone(), id]); }
    let failed = |_| Error::new("password", "This password cannot be used in a PDF. Try letters, numbers and common signs.");
    let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let key = random();
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true, crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), filter)]), file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(), string_filter: b"StdCF".to_vec(), owner_password: password, user_password: password, permissions: Permissions::all(),
    }).map_err(failed)?;
    d.encrypt(&state).map_err(failed)?;
    let mut bytes = vec![];
    d.save_to(&mut bytes)?;
    // It must open with the password, and must not open without it.
    still_whole(&bytes, Some(password), pages)?;
    if Document::load_mem(&bytes).is_ok_and(|d| !d.is_encrypted()) { return Err(Error::new("pdf", "The new PDF did not pass its check, so nothing was saved. Your file is unchanged.")); }
    let saved = finish(&beside(path, dir, "protected"), |p| Ok(std::fs::write(p, &bytes)?))?;
    Ok(json!({"path": saved.to_string_lossy(), "signed": sign}))
}

/// Saves a copy without a password. Only the right password opens the original.
pub fn unlock(path: &Path, password: &str, dir: Option<&Path>) -> Result<Value> {
    let d = Document::load(path).map_err(pdf_error)?;
    if !d.is_encrypted() {
        return Err(if d.was_encrypted() { Error::new("limited", "This PDF opens without a password. Its author only limited what can be done with it, and Everpane leaves that as it is.") } else { Error::invalid("This PDF has no password.") });
    }
    drop(d);
    let mut d = Document::load_with_password(path, password).ok().filter(|d| !d.is_encrypted() && !d.get_pages().is_empty()).ok_or_else(|| Error::new("password", "This password does not open the PDF."))?;
    let (pages, sign) = (d.get_pages().len(), signed(&d));
    let bytes = written(&mut d)?;
    still_whole(&bytes, None, pages)?;
    let saved = finish(&beside(path, dir, "without password"), |p| Ok(std::fs::write(p, &bytes)?))?;
    Ok(json!({"path": saved.to_string_lossy(), "signed": sign}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages;
    use lopdf::dictionary;

    fn no() -> AtomicBool { AtomicBool::new(false) }
    fn quiet() -> impl Fn(usize, usize) + Sync { |_, _| {} }

    /// Soft hills with a little noise, like a photo.
    fn photo(w: u32, h: u32) -> image::RgbImage {
        image::RgbImage::from_fn(w, h, |x, y| {
            let n = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(2_246_822_519) >> 28;
            let f = |a: f64, b: f64| (128.0 + 100.0 * ((x as f64 / w as f64 * a).sin() * (y as f64 / h as f64 * b).cos())) as u32;
            image::Rgb([(f(5.0, 3.0) + n).min(255) as u8, (f(2.0, 7.0) + n).min(255) as u8, (f(9.0, 2.0) + n).min(255) as u8])
        })
    }

    /// Pages with one photo each: as a JPG, stored without loss, in grey, with a soft edge.
    fn scans(dir: &Path) -> PathBuf {
        let mut d = Document::with_version("1.5");
        let pages = d.new_object_id();
        let mut kids: Vec<Object> = vec![];
        let (w, h) = (1654u32, 2339u32); // A4 with 200 dots per inch
        let pic = photo(w, h);
        let mut jpg = vec![];
        jpeg_encoder::Encoder::new(&mut jpg, 96).encode(pic.as_raw(), w as u16, h as u16, jpeg_encoder::ColorType::Rgb).unwrap();
        let grey: Vec<u8> = pic.pixels().map(|p| p[1]).collect();
        let soft: Vec<u8> = (0..w * h).map(|i| if i % w < w / 2 { 255 } else { 90 }).collect();
        let base = |space: &str| dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => w as i64, "Height" => h as i64, "ColorSpace" => space, "BitsPerComponent" => 8 };
        let packed = |x: Dictionary, b: Vec<u8>| { let mut s = Stream::new(x, b); s.compress().unwrap(); s };
        let mask = d.add_object(packed(base("DeviceGray"), soft));
        let mut one = base("DeviceRGB"); one.set("Filter", "DCTDecode");
        let mut four = one.clone(); four.set("SMask", mask);
        let list = [Stream::new(one, jpg.clone()).with_compression(false), packed(base("DeviceRGB"), pic.into_raw()), packed(base("DeviceGray"), grey), Stream::new(four, jpg).with_compression(false)];
        let font = d.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
        for s in list {
            let img = d.add_object(s);
            let c = d.add_object(Stream::new(dictionary! {}, b"q 595 0 0 842 0 0 cm /I Do Q BT /F 24 Tf 60 60 Td (Certificate of Asha Rao) Tj ET".to_vec()));
            kids.push(d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => c, "Resources" => dictionary! { "XObject" => dictionary! { "I" => img }, "Font" => dictionary! { "F" => font } } }).into());
        }
        d.objects.insert(pages, dictionary! { "Type" => "Pages", "Count" => kids.len() as i64, "Kids" => kids, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()] }.into());
        let info = d.add_object(dictionary! { "Title" => Object::string_literal("Marksheet 2024") });
        let root = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", root);
        d.trailer.set("Info", info);
        let p = dir.join("scan.pdf");
        d.save(&p).unwrap();
        p
    }
    /// How far two pages are apart, from 0 to 255, as Windows draws them.
    fn apart(a: &Path, b: &Path, page: u32) -> f64 {
        let look = |p: &Path| image::load_from_memory(&pages::pdf_page(p, page, 500).unwrap().0).unwrap().to_rgb8();
        let (a, b) = (look(a), look(b));
        assert_eq!(a.dimensions(), b.dimensions());
        a.as_raw().iter().zip(b.as_raw()).map(|(x, y)| x.abs_diff(*y) as f64).sum::<f64>() / a.as_raw().len() as f64
    }

    #[test]
    fn a_pdf_gets_smaller_and_still_looks_the_same() {
        let t = tempfile::tempdir().unwrap();
        let p = scans(t.path());
        let original = std::fs::read(&p).unwrap();
        let sizes: Vec<u64> = (0..3).map(|l| {
            let r = shrink(&p, l, None, None, &no(), &quiet()).unwrap();
            let out = PathBuf::from(r["path"].as_str().unwrap());
            assert_eq!((r["pictures"].as_i64(), r["reached"].as_bool(), std::fs::metadata(&out).unwrap().len() as i64), (Some(4), Some(true), r["after"].as_i64().unwrap()), "{r}");
            for page in 0..4 { let far = apart(&p, &out, page); assert!(far < 4.0, "level {l}, page {page}: {far}"); }
            // The text stays text, and the name of the document stays.
            assert!(pages::text_of(&out, "pdf", &|| false).unwrap().contains("Certificate of Asha Rao"));
            r["after"].as_u64().unwrap()
        }).collect();
        assert!(sizes[0] < original.len() as u64 / 2 && sizes[1] < sizes[0] && sizes[2] < sizes[1], "{} {sizes:?}", original.len());
        assert_eq!(std::fs::read(&p).unwrap(), original);
        assert!(t.path().join("scan smaller.pdf").exists() && t.path().join("scan smaller (3).pdf").exists());
    }

    #[test]
    fn a_target_size_is_met_or_reported_honestly() {
        let t = tempfile::tempdir().unwrap();
        let p = scans(t.path());
        let run = |kb: u64| shrink(&p, 0, Some(kb * 1024), None, &no(), &quiet()).unwrap();
        for kb in [1_000, 400] {
            let r = run(kb);
            assert!(r["reached"] == true && r["after"].as_u64().unwrap() <= kb * 1024, "{kb}: {r}");
        }
        assert!(run(2_000)["quality"].as_i64() > run(400)["quality"].as_i64(), "the best quality that fits");
        let r = run(5);
        assert!(r["reached"] == false && r["quality"] == 30 && r["path"].is_string(), "{r}");
        assert_eq!(run(1_000_000)["why"], "fits");
        // A second time there is nothing left to gain, and no useless file appears.
        let small = shrink(&p, 2, None, None, &no(), &quiet()).unwrap()["path"].as_str().unwrap().to_string();
        let files = std::fs::read_dir(t.path()).unwrap().count();
        let again = shrink(Path::new(&small), 2, None, None, &no(), &quiet()).unwrap();
        assert_eq!((again["why"].as_str(), again["path"].is_null()), (Some("compact"), true));
        assert_eq!(shrink(&p, 0, None, None, &AtomicBool::new(true), &quiet()).unwrap_err().code, "cancelled");
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), files);
    }

    #[test]
    fn a_password_protects_a_copy_and_comes_off_again() {
        let t = tempfile::tempdir().unwrap();
        let p = scans(t.path());
        let original = std::fs::read(&p).unwrap();
        for password in ["Marksheet-2024!", "पासवर्ड १२३", "zwei Wörter"] {
            let out = PathBuf::from(lock(&p, password, None).unwrap()["path"].as_str().unwrap());
            let raw = std::fs::read(&out).unwrap();
            let has = |b: &[u8], w: &str| b.windows(w.len()).any(|x| x == w.as_bytes());
            assert!(has(&original, "Marksheet 2024") && !has(&raw, "Marksheet 2024") && !has(&raw, password), "nothing readable is left");
            assert_eq!((look(&out).unwrap()["locked"].as_bool(), look(&out).unwrap()["pages"].is_null()), (Some(true), true));
            // The small PDF reader inside Windows does not know this kind of protection at
            // all, so it can only show the copy without a password, further down.
            assert!(pages::pdf_page(&out, 0, 200).is_err());
            assert_eq!(files_error(crate::files::pdf_info(&out)), "password");
            assert_eq!(files_error(unlock(&out, "wrong", None)), "password");
            assert_eq!(files_error(unlock(&out, "", None)), "password");
            assert_eq!(files_error(lock(&out, "second", None)), "password");
            let back = PathBuf::from(unlock(&out, password, None).unwrap()["path"].as_str().unwrap());
            for page in 0..4 { assert!(apart(&p, &back, page) < 0.01); }
            assert_eq!(look(&back).unwrap()["locked"], false);
            for f in [out, back] { std::fs::remove_file(f).unwrap(); }
        }
        assert_eq!(std::fs::read(&p).unwrap(), original);
        assert!(lock(&p, "  ", None).is_err() && lock(&p, &"x".repeat(200), None).is_err() && unlock(&p, "x", None).unwrap_err().message.contains("no password"));
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 1);
    }
    fn files_error<T>(r: Result<T>) -> &'static str { r.err().map_or("none", |e| e.code) }

    #[test]
    fn limits_set_by_an_author_are_left_alone() {
        let t = tempfile::tempdir().unwrap();
        let mut d = Document::load(scans(t.path())).unwrap();
        let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
        let state = EncryptionState::try_from(EncryptionVersion::V5 { encrypt_metadata: true, crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), filter)]), file_encryption_key: &[7; 32], stream_filter: b"StdCF".to_vec(), string_filter: b"StdCF".to_vec(), owner_password: "author", user_password: "", permissions: Permissions::PRINTABLE }).unwrap();
        d.encrypt(&state).unwrap();
        let p = t.path().join("limited.pdf");
        d.save(&p).unwrap();
        assert_eq!((look(&p).unwrap()["limited"].as_bool(), look(&p).unwrap()["locked"].as_bool()), (Some(true), Some(false)));
        assert_eq!((files_error(unlock(&p, "x", None)), files_error(lock(&p, "x", None))), ("limited", "limited"));
    }
}

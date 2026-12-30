//! Word, PDF and Markdown: one kind of document becomes another, always as a new
//! file. Word files are converted by the user's own Word, on temporary copies.
//! Everything else is done here. Nothing leaves this PC.

mod docx;
mod pdf;
mod word;

use crate::{api::App, db::unique_path, docs, pages, Error, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use word::Make;

/// What Word can open to make a PDF.
const TO_PDF: &[&str] = &["docx", "doc", "docm", "rtf", "odt", "md", "txt"];
/// What can become a Word file.
const TO_WORD: &[&str] = &["pdf", "md", "txt"];
const MOST_BYTES: u64 = 60 << 20;
/// A text that is longer than this is not a note any more, and the editor would be slow.
const MOST_TEXT: usize = 2_000_000;
const SCANNED_PAGES: u32 = 20;

fn ext(p: &Path) -> String { p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default() }
fn stem(p: &Path) -> String { p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() }

/// A folder of our own that disappears with everything in it.
struct Temp(PathBuf);
impl Temp {
    fn new() -> Result<Temp> { let p = std::env::temp_dir().join(format!("everpane-{}", uuid::Uuid::new_v4())); std::fs::create_dir(&p)?; Ok(Temp(p)) }
}
impl Drop for Temp { fn drop(&mut self) { for _ in 0..10 { if std::fs::remove_dir_all(&self.0).is_ok() { break; } std::thread::sleep(std::time::Duration::from_millis(100)); } } }

/// Copies under another name first, so an unfinished file never looks finished.
fn put(from: &Path, dest: &Path) -> Result<PathBuf> {
    let dest = unique_path(dest);
    let part = dest.with_extension("everpane-part");
    if let Err(e) = std::fs::copy(from, &part).and_then(|_| std::fs::rename(&part, &dest)) { let _ = std::fs::remove_file(&part); return Err(e.into()); }
    Ok(dest)
}
fn check(p: &Path) -> Result<()> {
    if std::fs::metadata(p)?.len() > MOST_BYTES { return Err(Error::new("too_large", "This file is larger than 60 MB.")); }
    // Word would ask the user about a file that is not what its name says.
    let mut head = [0u8; 8];
    let n = std::io::Read::read(&mut std::fs::File::open(p)?, &mut head)?;
    let (zip, old, rtf) = (head[..n].starts_with(b"PK"), head[..n].starts_with(&[0xD0, 0xCF, 0x11, 0xE0]), head[..n].starts_with(b"{\\rtf"));
    match ext(p).as_str() {
        // A document with a password is wrapped in the older kind of file.
        "docx" | "docm" if old => Err(Error::new("password", "This document has a password. Remove it in Word first, then try again.")),
        "docx" | "docm" | "odt" if !zip => Err(Error::new("damaged", "This is not a readable document. The file may be damaged.")),
        "doc" if !(zip || old || rtf) => Err(Error::new("damaged", "This is not a readable Word document. The file may be damaged.")),
        "rtf" if !rtf => Err(Error::new("damaged", "This is not a readable document. The file may be damaged.")),
        _ => Ok(()),
    }
}
fn open_pdf(p: &Path) -> Result<lopdf::Document> {
    let d = lopdf::Document::load(p).map_err(|_| Error::new("damaged", "This PDF is damaged or uses something Everpane cannot read."))?;
    if d.is_encrypted() { return Err(Error::new("password", "This PDF has a password. Save a copy without it first, under PDF password.")); }
    Ok(d)
}

/// The text of a file as Markdown, with a remark if something was left out.
fn markdown(path: &Path, stop: &AtomicBool, word: &mut dyn FnMut(&Path, &Path, Make) -> Result<()>) -> Result<(String, Option<String>)> {
    check(path)?;
    let e = ext(path);
    let left_out = |n: usize| (n > 0).then(|| format!("{n} picture{} left out. Markdown holds text only.", if n == 1 { " was" } else { "s were" }));
    let (text, note) = match e.as_str() {
        "docx" | "docm" => { let (t, n) = docx::read(path)?; (t, left_out(n)) }
        // Word reads its older formats best, so it makes a .docx first.
        "doc" | "rtf" | "odt" => {
            let t = Temp::new()?;
            let (a, b) = (t.0.join(format!("source.{e}")), t.0.join("text.docx"));
            std::fs::copy(path, &a)?;
            word(&a, &b, Make::Docx)?;
            let (t, n) = docx::read(&b)?;
            (t, left_out(n))
        }
        "pdf" => {
            let d = open_pdf(path)?;
            let t = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pdf::read(&d, &|| stop.load(Ordering::Relaxed)))).unwrap_or_default();
            if t.chars().filter(|c| c.is_alphanumeric()).count() >= 20 { (t, Some("A PDF does not say what is a heading or a table. Everpane recognised them by size and position, so please check them.".into())) }
            else {
                let (t, more) = pages::recognise_pages(path, SCANNED_PAGES, &|| stop.load(Ordering::Relaxed))?;
                (t, Some(format!("These pages are pictures. Windows recognised the words, so please check them.{}", if more { format!(" Only the first {SCANNED_PAGES} pages were read.") } else { String::new() })))
            }
        }
        "pptx" => {
            let t = pages::slides(path)?.into_iter().enumerate().map(|(i, s)| { let mut l = s.lines().map(str::trim).filter(|l| !l.is_empty()); format!("## {}\n\n{}", l.next().map_or(format!("Slide {}", i + 1), String::from), l.map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n")) }).collect::<Vec<_>>().join("\n\n");
            (t, Some("Each slide became a heading with its lines below. Pictures were left out.".into()))
        }
        "csv" | "tsv" => (csv(&pages::plain_file(path, MOST_TEXT as u64)?), None),
        e if pages::PICTURES.contains(&e) => (pages::words_of_picture(path)?, Some("Windows recognised these words in the picture, so please check them.".into())),
        "xlsx" | "xls" => return Err(Error::new("unsupported", "Excel files cannot be read yet. Save the sheet as CSV in Excel, then choose that file.")),
        "md" | "markdown" | "txt" | "log" | "json" | "xml" | "tex" | "bib" | "html" | "htm" => (pages::plain_file(path, MOST_TEXT as u64)?, None),
        _ => return Err(Error::new("unsupported", "Everpane cannot read the text of this kind of file.")),
    };
    if stop.load(Ordering::Relaxed) { return Err(Error::new("cancelled", "Cancelled.")); }
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    if text.trim().is_empty() { return Err(Error::new("empty", "No text was found in this file.")); }
    Ok((text, note))
}

/// A table from values separated by commas, semicolons or tabs.
fn csv(s: &str) -> String {
    let first = s.lines().next().unwrap_or_default();
    let cut = [',', ';', '\t'].into_iter().max_by_key(|c| first.matches(*c).count()).unwrap_or(',');
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut c = s.trim_end().chars().peekable();
    while let Some(x) = c.next() {
        match x {
            '"' if quoted && c.peek() == Some(&'"') => { c.next(); cell.push('"'); }
            '"' if quoted || cell.is_empty() => quoted = !quoted,
            x if x == cut && !quoted => row.push(std::mem::take(&mut cell)),
            '\n' if !quoted => { row.push(std::mem::take(&mut cell)); rows.push(std::mem::take(&mut row)); }
            '\r' => {}
            x => cell.push(x),
        }
    }
    row.push(cell);
    rows.push(row);
    docx::table(&rows)
}

impl App {
    pub(crate) fn convert_tools(&self) -> Value { json!({"word": word::installed()}) }

    /// Turns files into PDF or Word files. `words_only` makes a clean Word file with
    /// the text of a PDF instead of a copy of its layout. The files go to `dir`, or
    /// beside their originals.
    pub(crate) fn convert(&self, paths: &[PathBuf], to: &str, words_only: bool, dir: Option<&Path>) -> Result<Vec<Value>> {
        let (cancel, _g) = self.start_job("files")?;
        let temp = Temp::new()?;
        let mut word: Option<word::Word> = None;
        // If Word does not start for one file, it does not start for the next one either.
        let mut no_start: Option<(&'static str, String)> = None;
        let mut out = vec![];
        for (i, p) in paths.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) { break; }
            self.tell("convert", json!({"at": i}));
            let mut note = None;
            let made = (|| -> Result<PathBuf> {
                check(p)?;
                let e = ext(p);
                let (list, what) = if to == "pdf" { (TO_PDF, "Only Word, Markdown and text files can become a PDF here.") } else { (TO_WORD, "Only PDF, Markdown and text files can become a Word file here.") };
                if !list.contains(&e.as_str()) { return Err(Error::new("unsupported", what)); }
                let (from, done) = (temp.0.join(format!("{}.{e}", uuid::Uuid::new_v4())), temp.0.join(format!("{}.{to}", uuid::Uuid::new_v4())));
                // One Word serves all files of a run.
                let mut ask = |a: &Path, b: &Path, m: Make| -> Result<()> {
                    if let Some((c, m)) = &no_start { return Err(Error::new(c, m.clone())); }
                    if word.is_none() { word = Some(word::Word::start(&cancel).inspect_err(|e| if e.code != "cancelled" { no_start = Some((e.code, e.message.clone())) })?); }
                    let r = word.as_ref().map_or(Ok(()), |w| w.convert(a, b, m, &cancel));
                    // After a failure the next file gets a fresh Word.
                    if r.is_err() { word = None; }
                    r
                };
                match (e.as_str(), to) {
                    ("pdf", "docx") if words_only => { let (t, n) = markdown(p, &cancel, &mut ask)?; note = n; docx::write(&t, &done)?; }
                    ("pdf", "docx") => {
                        let scan = pdf::read(&open_pdf(p)?, &|| false).chars().filter(|c| c.is_alphanumeric()).count() < 20;
                        std::fs::copy(p, &from)?;
                        ask(&from, &done, Make::Docx)?;
                        if scan { note = Some("The pages are pictures, and Word keeps them as pictures. For words you can edit, choose \"Text only\".".into()); }
                    }
                    ("md", "docx") => docx::write(&pages::plain_file(p, MOST_TEXT as u64)?, &done)?,
                    ("txt", "docx") => docx::write(&as_written(&pages::plain_file(p, MOST_TEXT as u64)?), &done)?,
                    ("md" | "txt", _) => {
                        let (t, between) = (pages::plain_file(p, MOST_TEXT as u64)?, from.with_extension("docx"));
                        docx::write(&if e == "txt" { as_written(&t) } else { t }, &between)?;
                        ask(&between, &done, Make::Pdf)?;
                    }
                    _ => { std::fs::copy(p, &from)?; ask(&from, &done, Make::Pdf)?; }
                }
                put(&done, &dir.or(p.parent()).unwrap_or(Path::new(".")).join(format!("{}.{to}", stem(p))))
            })();
            match made {
                Ok(f) => out.push(json!({"from": p, "path": f, "note": note})),
                Err(e) if e.code == "cancelled" => break,
                Err(e) => out.push(json!({"from": p, "error": e.message, "code": e.code})),
            }
        }
        if cancel.load(Ordering::Relaxed) && out.is_empty() { return Err(Error::new("cancelled", "Cancelled.")); }
        Ok(out)
    }

    /// The same for a document kept in Everpane. The result is kept beside it.
    pub(crate) fn convert_document(self: &Arc<Self>, id: &str, to: &str, words_only: bool) -> Result<Value> {
        let (d, folder) = { let c = self.conn(); (docs::find(&c, &self.dir, id)?, docs::folder_of(&c, id)?) };
        let t = Temp::new()?;
        let copy = t.0.join(docs::clean_name(&d.title, &d.ext));
        std::fs::copy(&d.path, &copy)?;
        let made = if to == "md" {
            let (text, note) = self.markdown_of(&copy)?;
            let p = t.0.join(docs::clean_name(&d.title, "md"));
            std::fs::write(&p, text)?;
            json!({"path": p, "note": note})
        } else { self.convert(&[copy], to, words_only, Some(&t.0))?.remove(0) };
        if let Some(e) = made["error"].as_str() { return Err(Error::new(if made["code"] == "no_word" { "no_word" } else { "convert" }, e)); }
        let mut r = self.docs_add(&[made["path"].as_str().unwrap_or_default().to_string()], folder.as_deref())?;
        r["note"] = made["note"].clone();
        Ok(r)
    }

    pub(crate) fn markdown_of(&self, path: &Path) -> Result<(String, Option<String>)> {
        let (cancel, _g) = self.start_job("files")?;
        markdown(path, &cancel, &mut |a, b, m| word::Word::start(&cancel)?.convert(a, b, m, &cancel))
    }

    /// Saves text as a new .md file, either at `dest` or in My Documents.
    pub(crate) fn markdown_save(self: &Arc<Self>, text: &str, dest: Option<&Path>, name: &str, folder: Option<&str>) -> Result<Value> {
        if text.trim().is_empty() { return Err(Error::invalid("There is no text yet.")); }
        let text = text.replace("\r\n", "\n").trim_end().to_string() + "\n";
        let t = Temp::new()?;
        let p = t.0.join(docs::clean_name(name, "md"));
        std::fs::write(&p, text)?;
        match dest { Some(d) => Ok(json!({"path": put(&p, d)?})), None => self.docs_add(&[p.to_string_lossy().into()], folder) }
    }
}

/// A plain text file keeps its lines, and its signs mean nothing special.
fn as_written(s: &str) -> String {
    s.lines().map(|l| if l.trim().is_empty() { String::new() } else { format!("{}  ", l.trim_end().chars().flat_map(|c| (matches!(c, '*' | '`' | '\\' | '[' | '#' | '|' | '>' | '-')).then_some('\\').into_iter().chain([c])).collect::<String>()) }).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::tests::pdf_saying;
    fn none(_: &Path, _: &Path, _: Make) -> Result<()> { Err(Error::new("no_word", "")) }
    fn go(p: &Path) -> Result<(String, Option<String>)> { markdown(p, &AtomicBool::new(false), &mut none) }

    const SAMPLE: &str = "# Curriculum Vitae\n\nAsha **Rao** wrote *two* papers, see [the list](https://example.org/a%20b).\n\n## Education\n\n- Bachelor of Science\n  - Physics & \"Maths\" < 100\n- Master of Science\n\n1. First\n2. Second\n\n| Subject | Marks |\n| --- | --- |\n| Physics | 91 |\n| A \\| B | 5\\*3 |\n\nThe end ☺";

    #[test]
    fn a_word_file_keeps_its_structure_both_ways() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("a.docx");
        docx::write(SAMPLE, &p).unwrap();
        let (back, note) = go(&p).unwrap();
        // The first row of a table is shown bold in Word, and that is how it comes back.
        assert_eq!(back.replace("| **Subject** | **Marks** |", "| Subject | Marks |"), SAMPLE);
        assert_eq!(note, None);
    }

    #[test]
    fn files_of_word_itself_are_understood() {
        use std::io::Write;
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("b.docx");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
        let parts = [
            ("word/styles.xml", r#"<w:styles><w:style w:styleId="berschrift1"><w:name w:val="heading 1"/></w:style><w:style w:styleId="Own"><w:name w:val="My own"/><w:basedOn w:val="berschrift1"/></w:style><w:style w:styleId="Dots"><w:name w:val="List Bullet"/><w:pPr><w:numPr><w:numId w:val="3"/></w:numPr></w:pPr></w:style></w:styles>"#),
            ("word/numbering.xml", r#"<w:numbering><w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum><w:num w:numId="3"><w:abstractNumId w:val="7"/></w:num></w:numbering>"#),
            ("word/document.xml", r#"<?xml version="1.0"?><w:document><w:body><w:p><w:pPr><w:pStyle w:val="Own"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>Über mich</w:t></w:r></w:p><w:p><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Bold </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">words </w:t></w:r><w:r><w:rPr><w:b w:val="0"/></w:rPr><w:t>and not</w:t></w:r><w:del><w:r><w:t>removed</w:t></w:r></w:del></w:p><w:p><w:pPr><w:pStyle w:val="Dots"/></w:pPr><w:r><w:t>One &amp;amp; two &#8364;</w:t></w:r></w:p><w:p><w:r><w:drawing><a:blip r:embed="x"/></w:drawing></w:r></w:p><w:p><w:r><w:t># no heading</w:t></w:r></w:p></w:body></w:document>"#),
        ];
        for (n, x) in parts { z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(x.as_bytes()).unwrap(); }
        z.finish().unwrap();
        let (md, note) = go(&p).unwrap();
        assert_eq!(md, "# Über mich\n\n**Bold words** and not\n\n- One &amp; two €\n\n\\# no heading");
        assert_eq!(note.unwrap(), "1 picture was left out. Markdown holds text only.");
        std::fs::write(&p, "no zip").unwrap();
        assert_eq!(go(&p).unwrap_err().code, "damaged");
    }

    /// A PDF with headings, a paragraph over two lines, a list and a table.
    fn page(path: &Path) {
        use lopdf::{dictionary, Object, Stream};
        let mut d = lopdf::Document::with_version("1.5");
        let pages = d.new_object_id();
        let font = |d: &mut lopdf::Document, n: &str| d.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => n, "Encoding" => "WinAnsiEncoding" });
        let (f1, f2) = (font(&mut d, "Helvetica"), font(&mut d, "Helvetica-Bold"));
        let lines = [(24, 50, 780, "F2", "Marksheet"), (15, 50, 740, "F2", "Results"), (10, 50, 715, "F1", "This student has passed all of the examinations of the first and of the second"), (10, 50, 702, "F1", "year with honours."), (10, 50, 680, "F1", "\\225 Physics laboratory"), (10, 50, 667, "F1", "\\225 Written thesis"),
            (10, 50, 640, "F1", "Subject"), (10, 250, 640, "F1", "Marks"), (10, 50, 625, "F1", "Physics"), (10, 250, 625, "F1", "91"), (10, 50, 610, "F1", "Chemistry"), (10, 250, 610, "F1", "88"), (10, 50, 580, "F2", "Passed")];
        let text: String = lines.iter().map(|(s, x, y, f, t)| format!("BT /{f} {s} Tf 1 0 0 1 {x} {y} Tm ({t}) Tj ET\n")).collect();
        let c = d.add_object(Stream::new(dictionary! {}, text.into_bytes()));
        let p = d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => c, "Resources" => dictionary! { "Font" => dictionary! { "F1" => f1, "F2" => f2 } }, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()] });
        d.objects.insert(pages, dictionary! { "Type" => "Pages", "Kids" => vec![Object::from(p)], "Count" => 1 }.into());
        let root = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", root);
        d.save(path).unwrap();
    }

    #[test]
    fn a_pdf_gives_headings_paragraphs_lists_and_tables() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("m.pdf");
        page(&p);
        let (md, note) = go(&p).unwrap();
        assert_eq!(md, "# Marksheet\n\n## Results\n\nThis student has passed all of the examinations of the first and of the second year with honours.\n\n- Physics laboratory\n- Written thesis\n\n| Subject | Marks |\n| --- | --- |\n| Physics | 91 |\n| Chemistry | 88 |\n\n**Passed**");
        assert!(note.unwrap().contains("please check"));
        pdf_saying(&p, &["Marksheet of Asha Rao", "Physics 91"]);
        assert!(go(&p).unwrap().0.contains("Asha Rao"));
    }

    #[test]
    fn files_that_are_not_what_they_say_never_reach_word() {
        let t = tempfile::tempdir().unwrap();
        for (name, bytes, code) in [("a.docx", &b"text"[..], "damaged"), ("b.docx", &[0xD0, 0xCF, 0x11, 0xE0, 1, 2, 3, 4], "password"), ("c.doc", b"<html>", "damaged"), ("d.rtf", b"", "damaged"), ("e.odt", b"P", "damaged")] {
            let p = t.path().join(name);
            std::fs::write(&p, bytes).unwrap();
            assert_eq!(check(&p).unwrap_err().code, code, "{name}");
        }
        for (name, bytes) in [("f.doc", &b"{\\rtf1 x}"[..]), ("g.rtf", b"{\\rtf1 x}"), ("h.md", b""), ("i.docx", b"PK\x03\x04....")] {
            let p = t.path().join(name);
            std::fs::write(&p, bytes).unwrap();
            check(&p).unwrap();
        }
    }

    /// Word asks about files it does not know. Nobody could answer, so Everpane gives up quickly.
    #[test]
    #[ignore]
    fn real_word_question_ends_the_try() {
        let t = tempfile::tempdir().unwrap();
        let p = |n: &str| t.path().join(n);
        std::fs::write(p("a.docx"), "not a document").unwrap();
        let (stop, clock) = (AtomicBool::new(false), std::time::Instant::now());
        let w = word::Word::start(&stop).unwrap();
        let e = w.convert(&p("a.docx"), &p("a.pdf"), Make::Pdf, &stop).unwrap_err();
        println!("{:?}: {}", clock.elapsed(), e.message);
        assert!(clock.elapsed().as_secs() < 25);
    }

    /// Tries files of one's own: set EVERPANE_FILES to paths separated by "|".
    #[test]
    #[ignore]
    fn real_word_own_files() {
        let t = tempfile::tempdir().unwrap();
        let app = Arc::new(App::open(t.path().join("data"), "test-", crate::gmail::Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap());
        let files: Vec<PathBuf> = std::env::var("EVERPANE_FILES").unwrap_or_default().split('|').filter(|s| !s.is_empty()).map(PathBuf::from).collect();
        let clock = std::time::Instant::now();
        let r = app.convert(&files, "pdf", false, Some(t.path())).unwrap();
        println!("{:?}\n{r:#?}", clock.elapsed());
    }

    /// Needs Microsoft Word, so it runs only when asked for: cargo test real_word -- --ignored
    #[test]
    #[ignore]
    fn real_word_converts_both_ways() {
        let t = tempfile::tempdir().unwrap();
        let app = Arc::new(App::open(t.path().join("data"), "test-", crate::gmail::Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap());
        let p = |n: &str| t.path().join(n);
        docx::write(SAMPLE, &p("cv.docx")).unwrap();
        std::fs::write(p("notes.md"), SAMPLE).unwrap();
        std::fs::write(p("bad.docx"), "no zip").unwrap();
        page(&p("marks.pdf"));
        let before = std::fs::read(p("cv.docx")).unwrap();
        let clock = std::time::Instant::now();
        let r = app.convert(&[p("cv.docx"), p("bad.docx"), p("notes.md"), p("picture.png")], "pdf", false, None).unwrap();
        println!("to PDF: {:?}\n{r:#?}", clock.elapsed());
        assert_eq!(r[0]["path"], json!(p("cv.pdf")));
        assert!(r[1]["error"].is_string() && r[3]["error"].is_string());
        assert_eq!(std::fs::read(p("cv.docx")).unwrap(), before);
        let (md, _) = go(&p("cv.pdf")).unwrap();
        println!("the PDF of Word as text:\n{md}\n");
        assert!(md.starts_with("# Curriculum Vitae") && md.contains("## Education") && md.contains("- Bachelor of Science") && md.contains("| Physics | 91 |"), "{md}");
        let clock = std::time::Instant::now();
        // The names cv.docx and marks.docx: the first is taken, so the result gets a number.
        let r = app.convert(&[p("cv.pdf"), p("marks.pdf")], "docx", false, None).unwrap();
        println!("to Word: {:?}\n{r:#?}", clock.elapsed());
        assert_eq!(r[0]["path"], json!(p("cv (2).docx")));
        let (back, _) = go(&p("cv (2).docx")).unwrap();
        println!("back from Word:\n{back}\n");
        for w in ["Curriculum Vitae", "Bachelor of Science", "Physics", "91"] { assert!(back.contains(w), "{w}"); }
        assert_eq!(app.convert(&[p("marks.pdf")], "docx", true, Some(&p("data"))).unwrap()[0]["error"], Value::Null);
        // Stopping ends the hidden Word quickly.
        let (a, f) = (app.clone(), p("marks.pdf"));
        let h = std::thread::spawn(move || a.convert(&[f], "docx", false, None).map_err(|e| e.code));
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let clock = std::time::Instant::now();
        app.cancel("files");
        println!("stopped: {:?} after {:?}", h.join().unwrap(), clock.elapsed());
        assert!(clock.elapsed().as_secs() < 12);
    }

    #[test]
    fn other_files_become_markdown_or_say_why_not() {
        let t = tempfile::tempdir().unwrap();
        let p = |n: &str, s: &str| { let p = t.path().join(n); std::fs::write(&p, s).unwrap(); p };
        assert_eq!(go(&p("a.csv", "Name;Marks\n\"Rao; Asha\";\"9\"\"1\"\nLi|n;8\n")).unwrap().0, "| Name | Marks |\n| --- | --- |\n| Rao; Asha | 9\"1 |\n| Li\\|n | 8 |");
        assert_eq!(go(&p("a.txt", "one\r\ntwo")).unwrap().0, "one\ntwo");
        assert_eq!(go(&p("a.txt", "  \n")).unwrap_err().code, "empty");
        assert_eq!(go(&p("a.xlsx", "x")).unwrap_err().code, "unsupported");
        assert_eq!(go(&p("a.rtf", "x")).unwrap_err().code, "damaged");
        assert_eq!(go(&p("a.rtf", "{\\rtf1 x}")).unwrap_err().code, "no_word");
        assert_eq!(as_written("a * b\n\n# c"), "a \\* b  \n\n\\# c  ");
    }
}

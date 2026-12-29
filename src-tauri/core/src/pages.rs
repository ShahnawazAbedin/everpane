//! Looks into documents with what Windows already has: its PDF renderer and its
//! text recognition. Both work on this PC, without a download and without the internet.

use crate::{Error, Result};
use std::io::{Cursor, Read};
use std::path::Path;
use windows::core::HSTRING;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};

/// Longest text kept for one document. Enough to find it and to ask about it.
const MOST_TEXT: usize = 60_000;
/// Larger files are kept like any other, but their contents are not read.
const MOST_BYTES: u64 = 60 << 20;
/// Text recognition looks at the first pages only.
const SCANNED_PAGES: u32 = 4;

pub const PICTURES: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];
const PLAIN: &[&str] = &["txt", "md", "csv", "log", "json", "xml", "tex", "bib", "ics", "vcf"];

fn failed(_: windows::core::Error) -> Error { Error::new("unsupported", "Windows cannot show this document.") }

/// WinRT work gets a thread of its own, so it never meets a thread that another
/// library has prepared differently.
fn apart<T: Send>(f: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    std::thread::scope(|s| s.spawn(f).join()).unwrap_or_else(|_| Err(Error::new("internal", "This document could not be read.")))
}

fn stream(bytes: &[u8]) -> windows::core::Result<InMemoryRandomAccessStream> {
    let s = InMemoryRandomAccessStream::new()?;
    let w = DataWriter::CreateDataWriter(&s)?;
    w.WriteBytes(bytes)?;
    w.StoreAsync()?.join()?;
    w.DetachStream()?;
    s.Seek(0)?;
    Ok(s)
}

fn small_enough(path: &Path) -> Result<()> {
    if std::fs::metadata(path)?.len() > MOST_BYTES { return Err(Error::new("too_large", "This file is too large for a preview.")); }
    Ok(())
}

/// One page as a PNG picture, and how many pages there are. Pages count from 0.
pub fn pdf_page(path: &Path, page: u32, width: u32) -> Result<(Vec<u8>, u32)> {
    small_enough(path)?;
    let bytes = std::fs::read(path)?;
    apart(move || {
        let run = || -> windows::core::Result<(Vec<u8>, u32)> {
            let doc = PdfDocument::LoadFromStreamAsync(&stream(&bytes)?)?.join()?;
            let count = doc.PageCount()?;
            let page = doc.GetPage(page)?;
            let options = PdfPageRenderOptions::new()?;
            options.SetDestinationWidth(width)?;
            let out = InMemoryRandomAccessStream::new()?;
            page.RenderWithOptionsToStreamAsync(&out, &options)?.join()?;
            let size = out.Size()? as u32;
            let r = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
            r.LoadAsync(size)?.join()?;
            let mut v = vec![0; size as usize];
            r.ReadBytes(&mut v)?;
            Ok((v, count))
        };
        run().map_err(failed)
    })
}

/// Text in a picture, found by the text recognition of Windows. Empty if there is
/// none, or if Windows has no recognition for the languages of this account.
fn recognise(picture: &[u8]) -> Result<String> {
    let img = image::load_from_memory(picture).map_err(|_| Error::new("unsupported", "This picture could not be read."))?;
    apart(move || {
        let run = || -> windows::core::Result<String> {
            let most = OcrEngine::MaxImageDimension()?.clamp(500, 2600);
            let img = if img.width().max(img.height()) > most { img.thumbnail(most, most) } else { img };
            let mut px = img.to_rgba8();
            let (w, h) = px.dimensions();
            for p in px.pixels_mut() { p.0.swap(0, 2); p.0[3] = 255; }
            let buffer = DataWriter::new()?;
            buffer.WriteBytes(px.as_raw())?;
            let map = SoftwareBitmap::CreateCopyFromBuffer(&buffer.DetachBuffer()?, BitmapPixelFormat::Bgra8, w as i32, h as i32)?;
            let Ok(engine) = OcrEngine::TryCreateFromUserProfileLanguages() else { return Ok(String::new()) };
            let found = engine.RecognizeAsync(&map)?.join()?;
            let lines: Vec<String> = found.Lines()?.into_iter().filter_map(|l| l.Text().ok()).map(|t: HSTRING| t.to_string()).collect();
            Ok(lines.join("\n"))
        };
        run().map_err(failed)
    })
}

/// The words of a document, for search and for questions about it. An empty text
/// means that nothing readable is in it.
pub fn text_of(path: &Path, ext: &str, stop: &dyn Fn() -> bool) -> Result<String> {
    small_enough(path)?;
    let text = match ext {
        "pdf" => pdf_text(path, stop)?,
        e if PICTURES.contains(&e) => recognise(&crate::image::preview(path, 2400)?)?,
        e if PLAIN.contains(&e) => plain(&read_some(path, 4 * MOST_TEXT as u64)?),
        "docx" => office(path, &|n| n == "word/document.xml")?,
        "odt" | "ods" | "odp" => office(path, &|n| n == "content.xml")?,
        "pptx" => office(path, &|n| n.starts_with("ppt/slides/slide"))?,
        "xlsx" => office(path, &|n| n == "xl/sharedStrings.xml")?,
        _ => String::new(),
    };
    Ok(tidy(&text))
}

/// The words in one picture, line by line.
pub fn words_of_picture(path: &Path) -> Result<String> { recognise(&crate::image::preview(path, 2400)?) }

/// The words of scanned pages, and whether there are more pages than that.
pub fn recognise_pages(path: &Path, most: u32, stop: &dyn Fn() -> bool) -> Result<(String, bool)> {
    let (mut out, mut page, mut count) = (vec![], 0, 1);
    while page < count.min(most) && !stop() {
        let (png, n) = pdf_page(path, page, 1700)?;
        out.push(recognise(&png)?);
        (page, count) = (page + 1, n);
    }
    Ok((out.join("\n\n"), count > most))
}

/// A text file as it is, with its line ends.
pub fn plain_file(path: &Path, most: u64) -> Result<String> { small_enough(path)?; Ok(plain(&read_some(path, most)?)) }

/// The words of each slide of a presentation.
pub fn slides(path: &Path) -> Result<Vec<String>> {
    let mut all = vec![];
    office_parts(path, &|n| n.starts_with("ppt/slides/slide"), &mut |s| { all.push(s); true })?;
    Ok(all)
}

fn read_some(path: &Path, most: u64) -> Result<Vec<u8>> {
    let mut v = vec![];
    std::fs::File::open(path)?.take(most).read_to_end(&mut v)?;
    Ok(v)
}

/// Text files come as UTF-8, or as UTF-16 with a mark at the start.
fn plain(b: &[u8]) -> String {
    let wide = |f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b[2..].chunks_exact(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>());
    if b.starts_with(&[0xff, 0xfe]) { wide(u16::from_le_bytes) } else if b.starts_with(&[0xfe, 0xff]) { wide(u16::from_be_bytes) } else { String::from_utf8_lossy(b).trim_start_matches('\u{feff}').to_string() }
}

/// Without empty lines, runs of spaces and unreadable signs.
fn tidy(s: &str) -> String {
    let mut out = String::new();
    for line in s.lines() {
        let l = line.split(|c: char| c.is_whitespace() || c.is_control() || c == '\u{fffd}' || c == '\0').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
        if l.is_empty() { continue; }
        if out.len() + l.len() > MOST_TEXT { break; }
        out += &l;
        out.push('\n');
    }
    out.trim_end().to_string()
}

fn pdf_text(path: &Path, stop: &dyn Fn() -> bool) -> Result<String> {
    // A file the PDF library cannot read may still be fine for Windows.
    let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let d = lopdf::Document::load(path).ok().filter(|d| !d.is_encrypted())?;
        let mut out = String::new();
        for n in d.get_pages().keys().take(200) {
            if stop() || out.len() > MOST_TEXT { break; }
            if let Ok(t) = d.extract_text_with_limit(&[*n], 50 << 20) { out += &t; out.push('\n'); }
        }
        Some(out)
    }));
    let written = written.ok().flatten().unwrap_or_default();
    if written.chars().filter(|c| c.is_alphanumeric()).count() >= 20 { return Ok(written); }
    // Hardly any text: these are scanned pages.
    let (mut out, mut page, mut count) = (String::new(), 0, 1);
    while page < count.min(SCANNED_PAGES) && !stop() {
        let (png, n) = pdf_page(path, page, 1700)?;
        out += &recognise(&png)?;
        out.push('\n');
        (page, count) = (page + 1, n);
    }
    Ok(out)
}

/// Office files are ZIP archives with XML inside. Only the words are taken.
fn office(path: &Path, wanted: &dyn Fn(&str) -> bool) -> Result<String> {
    let mut out = String::new();
    office_parts(path, wanted, &mut |s| { out += &s; out.push('\n'); out.len() <= MOST_TEXT })?;
    Ok(out)
}
fn office_parts(path: &Path, wanted: &dyn Fn(&str) -> bool, each: &mut dyn FnMut(String) -> bool) -> Result<()> {
    let bad = |_| Error::new("damaged", "This document is damaged or protected.");
    let mut z = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(bad)?;
    let mut names: Vec<String> = z.file_names().flatten().filter(|n| wanted(n)).map(String::from).collect();
    // slide2 comes before slide10
    names.sort_by_key(|n| (n.len(), n.clone()));
    for n in names {
        let mut xml = vec![];
        z.by_name(&n).map_err(bad)?.take(30 << 20).read_to_end(&mut xml)?;
        if !each(words(&String::from_utf8_lossy(&xml))) { break; }
    }
    Ok(())
}

fn words(xml: &str) -> String {
    let (mut out, mut rest) = (String::new(), xml);
    while let Some(a) = rest.find('<') {
        out += &rest[..a];
        let Some(b) = rest[a..].find('>') else { break };
        let tag = &rest[a + 1..a + b];
        let name = tag.split([' ', '/']).find(|s| !s.is_empty()).unwrap_or_default();
        match name {
            "w:p" | "a:p" | "text:p" | "text:h" | "si" if tag.starts_with('/') => out.push('\n'),
            "w:tab" | "text:tab" | "w:tc" | "table:table-cell" => out.push(' '),
            "w:br" | "text:line-break" => out.push('\n'),
            _ => {}
        }
        rest = &rest[a + b + 1..];
    }
    // The ampersand comes last, so "&amp;lt;" stays the text "&lt;".
    out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// Pages or the picture itself, small enough for a model that can see, and
/// whether there are more pages than that.
pub fn pictures_of(path: &Path, ext: &str, most: u32) -> Result<(Vec<Vec<u8>>, bool)> {
    if PICTURES.contains(&ext) { return Ok((vec![crate::image::preview(path, 1024)?], false)); }
    if ext != "pdf" { return Ok((vec![], false)); }
    let (first, count) = pdf_page(path, 0, 1000)?;
    let mut all = vec![first];
    for n in 1..count.min(most) { all.push(pdf_page(path, n, 1000)?.0); }
    Ok((all, count > most))
}

/// A small picture for the list: JPG without transparency, on white paper.
pub fn small(path: &Path, ext: &str, max: u32) -> Result<Vec<u8>> {
    if PICTURES.contains(&ext) { return crate::image::preview(path, max); }
    if ext != "pdf" { return Err(Error::new("no_preview", "There is no preview for this kind of file.")); }
    let (png, _) = pdf_page(path, 0, max)?;
    let img = image::load_from_memory(&png).map_err(|_| Error::new("unsupported", "This page could not be shown."))?.to_rgb8();
    let mut out = Cursor::new(vec![]);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode_image(&img).map_err(|_| Error::new("unsupported", "This page could not be shown."))?;
    Ok(out.into_inner())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    /// A one-page PDF that says something in ordinary letters.
    pub fn pdf_saying(path: &Path, lines: &[&str]) {
        use lopdf::{dictionary, Document, Object, Stream};
        let mut d = Document::with_version("1.5");
        let pages = d.new_object_id();
        let font = d.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
        let text: String = lines.iter().enumerate().map(|(i, l)| format!("BT /F1 28 Tf 40 {} Td ({l}) Tj ET\n", 700 - i * 60)).collect();
        let c = d.add_object(Stream::new(dictionary! {}, text.into_bytes()));
        let page = d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => c, "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } }, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()] });
        d.objects.insert(pages, dictionary! { "Type" => "Pages", "Kids" => vec![Object::from(page)], "Count" => 1 }.into());
        let root = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", root);
        d.save(path).unwrap();
    }
    fn go(p: &Path, e: &str) -> Result<String> { text_of(p, e, &|| false) }

    #[test]
    fn written_and_scanned_documents_give_their_words() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("a.pdf");
        pdf_saying(&p, &["Marksheet of Asha Rao", "Physics 91 Chemistry 88"]);
        assert!(go(&p, "pdf").unwrap().contains("Asha Rao"));

        // The same page as a picture, and that picture as a PDF: only text recognition can read these.
        let (png, count) = pdf_page(&p, 0, 1200).unwrap();
        assert_eq!(count, 1);
        let q = t.path().join("scan.png");
        std::fs::write(&q, &png).unwrap();
        let scan = crate::files::images_to_pdf(&[q.to_string_lossy().into()], true, &t.path().join("scan.pdf"), &std::sync::atomic::AtomicBool::new(false)).unwrap();
        if OcrEngine::TryCreateFromUserProfileLanguages().is_ok() {
            for (f, e) in [(&q, "png"), (&scan, "pdf")] { let s = go(f, e).unwrap(); assert!(s.contains("Marksheet") && s.contains("91"), "{e}: {s}"); }
        }
        assert_eq!(go(&scan, "pdf").is_ok(), true);
        assert!(pdf_page(&p, 5, 100).is_err());
        let bad = t.path().join("bad.pdf");
        std::fs::write(&bad, "no pdf").unwrap();
        assert!(go(&bad, "pdf").is_err() && small(&bad, "pdf", 200).is_err());
        let thumb = image::load_from_memory(&small(&p, "pdf", 320).unwrap()).unwrap();
        assert_eq!(thumb.width(), 320);
        assert_eq!(small(&p, "docx", 320).unwrap_err().code, "no_preview");
    }

    #[test]
    fn office_and_text_files_give_their_words() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("cv.docx");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
        z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all("<w:document><w:p><w:r><w:t>Curriculum</w:t></w:r><w:r><w:tab/><w:t xml:space=\"preserve\">Vitae &amp;lt; R&amp;D</w:t></w:r></w:p><w:p><w:t>Zoë 東京</w:t></w:p></w:document>".as_bytes()).unwrap();
        z.finish().unwrap();
        assert_eq!(go(&p, "docx").unwrap(), "Curriculum Vitae &lt; R&D\nZoë 東京");
        let q = t.path().join("a.txt");
        std::fs::write(&q, [vec![0xff, 0xfe], "Grüße\r\n\r\n  aus   Köln".encode_utf16().flat_map(u16::to_le_bytes).collect()].concat()).unwrap();
        assert_eq!(go(&q, "txt").unwrap(), "Grüße\naus Köln");
        assert_eq!(go(&q, "xyz").unwrap(), "");
        assert!(go(&q, "docx").is_err());
        std::fs::write(&q, "word ".repeat(100_000).replace("word word word word word word word word ", "words\n")).unwrap();
        assert!(go(&q, "txt").unwrap().len() <= MOST_TEXT);
    }
}

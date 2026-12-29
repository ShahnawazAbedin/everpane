//! Word files (.docx) to Markdown and back, without Word: headings, lists, tables,
//! bold and italic words and links. Pictures and page layout are not part of Markdown.

use crate::{Error, Result};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;

// ---- a small reader for XML -------------------------------------------------

pub enum Tok<'a> { Open(&'a str, &'a str, bool), Close(&'a str), Text(&'a str) }
fn local(n: &str) -> &str { n.rsplit(':').next().unwrap_or(n) }
pub fn toks(xml: &str) -> impl Iterator<Item = Tok<'_>> {
    let mut rest = xml;
    std::iter::from_fn(move || loop {
        if rest.is_empty() { return None; }
        let Some(a) = rest.find('<') else { let t = rest; rest = ""; return Some(Tok::Text(t)) };
        if a > 0 { let t = &rest[..a]; rest = &rest[a..]; return Some(Tok::Text(t)); }
        let b = if rest.starts_with("<!--") { rest.find("-->").map(|e| e + 2) } else { rest.find('>') };
        let Some(b) = b else { rest = ""; return None };
        let tag = &rest[1..b];
        rest = &rest[b + 1..];
        if tag.starts_with(['?', '!']) { continue; }
        if let Some(n) = tag.strip_prefix('/') { return Some(Tok::Close(local(n.trim()))); }
        let alone = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let n = tag.find(char::is_whitespace).unwrap_or(tag.len());
        return Some(Tok::Open(local(&tag[..n]), &tag[n..], alone));
    })
}
/// The ampersand comes last, so "&amp;lt;" stays the text "&lt;".
pub fn plain(s: &str) -> String {
    if !s.contains('&') { return s.into(); }
    let named = s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
    let mut out = String::new();
    let mut rest = named.as_str();
    while let Some(a) = rest.find("&#") {
        out += &rest[..a];
        let Some(e) = rest[a..].find(';').filter(|e| *e < 12) else { out += "&#"; rest = &rest[a + 2..]; continue };
        let n = &rest[a + 2..a + e];
        match n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) { Some(c) => out.push(c), None => out += &rest[a..=a + e] }
        rest = &rest[a + e + 1..];
    }
    (out + rest).replace("&amp;", "&")
}
fn attr(attrs: &str, name: &str) -> Option<String> {
    let mut rest = attrs;
    while let Some(eq) = rest.find('=') {
        let (key, after) = (rest[..eq].trim(), rest[eq + 1..].trim_start());
        let q = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let end = after[1..].find(q)?;
        if local(key) == name { return Some(plain(&after[1..=end])); }
        rest = &after[end + 2..];
    }
    None
}
/// <w:b/> means yes, <w:b w:val="0"/> means no.
fn on(attrs: &str) -> bool { !matches!(attr(attrs, "val").as_deref(), Some("0" | "false" | "none")) }

// ---- Word to Markdown -------------------------------------------------------

#[derive(Clone, Default, PartialEq)]
pub struct Span { pub text: String, pub bold: bool, pub italic: bool, pub link: Option<String> }

/// Words with their marks. A mark must touch a letter, so spaces move outside.
pub fn spans(list: &[Span], heading: bool) -> String {
    let mut merged: Vec<Span> = vec![];
    for s in list.iter().filter(|s| !s.text.is_empty()) {
        let mut s = s.clone();
        if heading { s.bold = false; }
        match merged.last_mut() {
            Some(l) if (l.bold, l.italic, &l.link) == (s.bold, s.italic, &s.link) => l.text += &s.text,
            // Spaces take the look of what stands before them, so one bold sentence stays one.
            Some(l) if s.text.trim().is_empty() && s.link.is_none() && l.link.is_none() => l.text += &s.text,
            _ => merged.push(s),
        }
    }
    let mut out = String::new();
    for s in &merged {
        let (t, mark) = (s.text.trim(), match (s.bold, s.italic) { (true, true) => "***", (true, _) => "**", (_, true) => "*", _ => "" });
        if t.is_empty() { out += &s.text; continue; }
        let (front, back) = (&s.text[..s.text.len() - s.text.trim_start().len()], &s.text[s.text.trim_end().len()..]);
        let safe = escape(t);
        out += front;
        out += &match &s.link { Some(u) => format!("{mark}[{safe}]({}){mark}", u.replace(' ', "%20").replace(')', "%29")), None => format!("{mark}{safe}{mark}") };
        out += back;
    }
    out.trim().to_string()
}
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() { if matches!(c, '*' | '`' | '\\' | '[' | ']') { out.push('\\'); } out.push(c); }
    out
}
/// A line that would look like a heading or a list by accident.
pub fn line_start(s: &str) -> String {
    let n = s.chars().take_while(char::is_ascii_digit).count();
    if s.starts_with(['#', '>']) || s.starts_with("- ") || s.starts_with("+ ") { format!("\\{s}") }
    else if n > 0 && n < 4 && s[n..].starts_with(". ") { format!("{}\\{}", &s[..n], &s[n..]) } else { s.into() }
}
pub fn table(rows: &[Vec<String>]) -> String {
    let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
    let line = |r: &[String]| format!("| {} |", (0..wide).map(|i| r.get(i).map_or(String::new(), |c| c.replace('|', "\\|").split('\n').map(str::trim).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" "))).collect::<Vec<_>>().join(" | "));
    let mut out = vec![];
    for (i, r) in rows.iter().enumerate() { out.push(line(r)); if i == 0 { out.push(format!("|{}", " --- |".repeat(wide))); } }
    out.join("\n")
}

#[derive(Default, Clone)]
struct Style { heading: usize, num: Option<(String, usize)>, based: Option<String> }
fn styles(xml: &str) -> HashMap<String, Style> {
    let mut all: HashMap<String, Style> = HashMap::new();
    let (mut id, mut s, mut level) = (String::new(), Style::default(), 0);
    for t in toks(xml) {
        match t {
            Tok::Open("style", a, _) => { id = attr(a, "styleId").unwrap_or_default(); s = Style::default(); level = 0; }
            Tok::Open("name", a, _) if s.heading == 0 => { let n = attr(a, "val").unwrap_or_default().to_lowercase(); s.heading = if n == "title" { 1 } else { n.strip_prefix("heading ").and_then(|x| x.parse().ok()).unwrap_or(0) }; }
            Tok::Open("basedOn", a, _) => s.based = attr(a, "val"),
            Tok::Open("ilvl", a, _) => level = attr(a, "val").and_then(|v| v.parse().ok()).unwrap_or(0),
            Tok::Open("numId", a, _) => s.num = attr(a, "val").map(|v| (v, level)),
            Tok::Close("style") => { all.insert(std::mem::take(&mut id), std::mem::take(&mut s)); }
            _ => {}
        }
    }
    all
}
/// For each list, which levels carry numbers instead of dots.
fn lists(xml: &str) -> HashMap<String, Vec<bool>> {
    let (mut kinds, mut out): (HashMap<String, Vec<bool>>, HashMap<String, Vec<bool>>) = Default::default();
    let (mut a_id, mut num, mut inside) = (String::new(), String::new(), false);
    for t in toks(xml) {
        match t {
            Tok::Open("abstractNum", a, _) => { a_id = attr(a, "abstractNumId").unwrap_or_default(); inside = true; }
            Tok::Close("abstractNum") => inside = false,
            Tok::Open("numFmt", a, _) if inside => kinds.entry(a_id.clone()).or_default().push(!matches!(attr(a, "val").as_deref(), Some("bullet" | "none"))),
            Tok::Open("num", a, _) => num = attr(a, "numId").unwrap_or_default(),
            Tok::Open("abstractNumId", a, _) if !inside => { if let Some(k) = attr(a, "val").and_then(|v| kinds.get(&v)) { out.insert(num.clone(), k.clone()); } }
            _ => {}
        }
    }
    out
}

struct Zip(zip::ZipArchive<std::fs::File>);
impl Zip {
    fn part(&mut self, name: &str) -> Option<String> {
        let mut v = vec![];
        self.0.by_name(name).ok()?.take(60 << 20).read_to_end(&mut v).ok()?;
        Some(String::from_utf8_lossy(&v).into_owned())
    }
}

/// The text with its structure, and how many pictures were left out.
pub fn read(path: &Path) -> Result<(String, usize)> {
    let bad = || Error::new("damaged", "This document is damaged or protected with a password.");
    let mut z = Zip(zip::ZipArchive::new(std::fs::File::open(path)?).map_err(|_| bad())?);
    let body = z.part("word/document.xml").ok_or_else(bad)?;
    let styles = styles(&z.part("word/styles.xml").unwrap_or_default());
    let lists = lists(&z.part("word/numbering.xml").unwrap_or_default());
    let links: HashMap<String, String> = toks(&z.part("word/_rels/document.xml.rels").unwrap_or_default()).filter_map(|t| match t { Tok::Open("Relationship", a, _) => Some((attr(a, "Id")?, attr(a, "Target")?)), _ => None }).collect();
    let style = |id: &str| { let (mut out, mut at) = (Style::default(), styles.get(id)); for _ in 0..8 { let Some(s) = at else { break }; if out.heading == 0 { out.heading = s.heading; } if out.num.is_none() { out.num = s.num.clone(); } at = s.based.as_ref().and_then(|b| styles.get(b)); } out };

    // Each block, and to which list it belongs.
    let (mut out, mut pictures): (Vec<(String, Option<String>)>, usize) = (vec![], 0);
    let (mut para, mut run, mut link): (Vec<Span>, Span, Option<String>) = Default::default();
    let (mut st, mut level, mut own_list, mut words, mut in_run, mut gone) = (Style::default(), 0usize, None::<String>, false, false, 0usize);
    let mut tables: Vec<(Vec<Vec<String>>, String)> = vec![];
    let mut count: HashMap<(String, usize), usize> = HashMap::new();
    for t in toks(&body) {
        match t {
            // Old versions of drawings and deleted words are in the file, but not on the page.
            Tok::Open("Fallback" | "del" | "moveFrom" | "instrText", _, false) => gone += 1,
            Tok::Close("Fallback" | "del" | "moveFrom" | "instrText") => gone = gone.saturating_sub(1),
            _ if gone > 0 => {}
            Tok::Open("p", _, alone) => { if !alone { para.clear(); st = Style::default(); level = 0; own_list = None; } }
            Tok::Open("pStyle", a, _) => st = style(&attr(a, "val").unwrap_or_default()),
            Tok::Open("ilvl", a, _) => level = attr(a, "val").and_then(|v| v.parse().ok()).unwrap_or(0),
            Tok::Open("numId", a, _) => own_list = attr(a, "val"),
            Tok::Open("hyperlink", a, _) => link = attr(a, "id").and_then(|i| links.get(&i).cloned()).filter(|u| u.starts_with("http") || u.starts_with("mailto:")),
            Tok::Close("hyperlink") => link = None,
            Tok::Open("r", _, false) => { run = Span { link: link.clone(), ..Default::default() }; in_run = true; }
            Tok::Close("r") => in_run = false,
            Tok::Open("b", a, _) if in_run => run.bold = on(a),
            Tok::Open("i", a, _) if in_run => run.italic = on(a),
            Tok::Open("t", _, alone) => words = !alone,
            Tok::Close("t") => words = false,
            Tok::Text(s) if words => para.push(Span { text: plain(s), ..run.clone() }),
            Tok::Open("tab", _, _) if in_run => para.push(Span { text: " ".into(), ..run.clone() }),
            Tok::Open("br" | "cr", a, _) if in_run && attr(a, "type").is_none() => para.push(Span { text: "\n".into(), ..run.clone() }),
            Tok::Open("noBreakHyphen", _, _) => para.push(Span { text: "-".into(), ..run.clone() }),
            Tok::Open("blip" | "imagedata", _, _) => pictures += 1,
            Tok::Open("tbl", _, _) => tables.push((vec![], String::new())),
            Tok::Open("tr", _, _) => { if let Some(t) = tables.last_mut() { t.0.push(vec![]); } }
            Tok::Open("tc", _, _) => { if let Some(t) = tables.last_mut() { t.1.clear(); } }
            Tok::Close("tc") => { if let Some(t) = tables.last_mut() { let c = std::mem::take(&mut t.1); if let Some(r) = t.0.last_mut() { r.push(c); } } }
            Tok::Close("tbl") => {
                let Some((rows, _)) = tables.pop() else { continue };
                // A table inside a cell becomes the words of that cell. A table with one cell is only a frame.
                if let Some(up) = tables.last_mut() { up.1 += &rows.iter().map(|r| r.join(" ")).collect::<Vec<_>>().join("\n"); up.1.push('\n'); }
                else if rows.len() == 1 && rows[0].len() == 1 { out.push((rows[0][0].trim().replace('\n', "\n\n"), None)); }
                else if rows.iter().flatten().any(|c| !c.trim().is_empty()) { out.push((table(&rows), None)); }
            }
            Tok::Close("p") => {
                let s = spans(&para, st.heading > 0);
                para.clear();
                if let Some(t) = tables.last_mut() { if !s.is_empty() { t.1 += &s; t.1.push('\n'); } continue; }
                if s.is_empty() { continue; }
                if st.heading > 0 { out.push((format!("{} {}", "#".repeat(st.heading.min(6)), s.replace('\n', " ")), None)); continue; }
                let num = match &own_list { Some(n) if n == "0" => None, Some(n) => Some((n.clone(), level)), None => st.num.clone().map(|(n, l)| (n, l.max(level))) };
                match num {
                    Some((n, l)) => {
                        let ordered = lists.get(&n).and_then(|k| k.get(l)).copied().unwrap_or(false);
                        count.retain(|(m, k), _| *m != n || *k <= l);
                        let c = count.entry((n.clone(), l)).or_insert(0);
                        *c += 1;
                        out.push((format!("{}{} {}", "  ".repeat(l), if ordered { format!("{c}.") } else { "-".into() }, s.replace('\n', " ")), Some(n)));
                    }
                    None => out.push((s.lines().map(|l| line_start(l.trim())).collect::<Vec<_>>().join("  \n"), None)),
                }
            }
            _ => {}
        }
    }
    let mut md = String::new();
    for (i, (s, list)) in out.iter().enumerate() {
        if i > 0 { md += if list.is_some() && out[i - 1].1 == *list { "\n" } else { "\n\n" }; }
        md += s;
    }
    Ok((md, pictures))
}

// ---- Markdown to Word -------------------------------------------------------

fn xml(s: &str) -> String { s.chars().filter(|c| *c == '\t' || *c >= ' ').collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// `**bold**`, `*italic*`, `` `code` ``, `[text](address)` and `\*` inside a line.
fn runs(s: &str, links: &mut Vec<String>) -> String {
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut word, mut bold, mut italic, mut i) = (String::new(), String::new(), false, false, 0);
    let run = |t: &str, bold: bool, italic: bool, extra: &str| if t.is_empty() { String::new() } else { format!("<w:r><w:rPr>{}{}{extra}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", if bold { "<w:b/>" } else { "" }, if italic { "<w:i/>" } else { "" }, xml(t)) };
    let ahead = |from: usize, what: &str| { let w: Vec<char> = what.chars().collect(); (from..c.len().saturating_sub(w.len() - 1)).find(|n| c[*n..].starts_with(&w)) };
    while i < c.len() {
        let near = |n: usize| c.get(n).is_some_and(|x| !x.is_whitespace());
        if c[i] == '\\' && c.get(i + 1).is_some_and(char::is_ascii_punctuation) { word.push(c[i + 1]); i += 2; continue; }
        if c[i] == '*' {
            let n = c[i..].iter().take_while(|x| **x == '*').count().min(3);
            let opens = near(i + n) && !(if n == 1 { italic } else { bold });
            let closes = i > 0 && near(i - 1) && (if n == 1 { italic } else { bold });
            if closes || (opens && ahead(i + n, &"*".repeat(n)).is_some()) {
                out += &run(&std::mem::take(&mut word), bold, italic, "");
                if n != 1 { bold = !bold; }
                if n != 2 { italic = !italic; }
                i += n; continue;
            }
        }
        if c[i] == '`' { if let Some(e) = ahead(i + 1, "`") {
            out += &run(&std::mem::take(&mut word), bold, italic, "");
            out += &run(&c[i + 1..e].iter().collect::<String>(), bold, italic, "<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\" w:cs=\"Consolas\"/>");
            i = e + 1; continue;
        } }
        if c[i] == '[' { if let (Some(m), true) = (ahead(i + 1, "]("), true) { if let Some(e) = ahead(m + 2, ")") {
            let (label, url): (String, String) = (c[i + 1..m].iter().filter(|x| **x != '\\' && **x != '*').collect(), c[m + 2..e].iter().collect());
            if ["http://", "https://", "mailto:"].iter().any(|p| url.starts_with(p)) {
                out += &run(&std::mem::take(&mut word), bold, italic, "");
                links.push(url);
                out += &format!("<w:hyperlink r:id=\"L{}\">{}</w:hyperlink>", links.len(), run(&label, bold, italic, "<w:color w:val=\"0563C1\"/><w:u w:val=\"single\"/>"));
                i = e + 1; continue;
            }
        } } }
        word.push(c[i]);
        i += 1;
    }
    out + &run(&word, bold, italic, "")
}

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="140" w:line="271" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>@<w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:basedOn w:val="Normal"/><w:pPr><w:ind w:left="480"/></w:pPr><w:rPr><w:i/><w:color w:val="555555"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Code"><w:name w:val="Code"/><w:basedOn w:val="Normal"/><w:pPr><w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/><w:spacing w:after="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:cs="Consolas"/><w:sz w:val="20"/></w:rPr></w:style></w:styles>"#;

/// A clean Word document from Markdown.
pub fn write(md: &str, dest: &Path) -> Result<()> {
    let (mut body, mut links, mut numbered, mut in_list): (String, Vec<String>, usize, bool) = Default::default();
    let para = |props: &str, inner: &str| format!("<w:p><w:pPr>{props}</w:pPr>{inner}</w:p>");
    let lines: Vec<&str> = md.lines().collect();
    let cells = |l: &str| -> Vec<String> { let t = l.trim().trim_start_matches('|').replace("\\|", "\u{1}"); t.trim_end().trim_end_matches('|').split('|').map(|c| c.trim().replace('\u{1}', "|")).collect() };
    let divider = |l: &str| { let t = l.trim(); t.contains('-') && t.contains('|') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) };
    let mut i = 0;
    while i < lines.len() {
        let (l, t) = (lines[i], lines[i].trim());
        let hashes = t.chars().take_while(|c| *c == '#').count();
        let digits = t.chars().take_while(char::is_ascii_digit).count();
        let dot = ["- ", "* ", "+ "].iter().any(|b| t.starts_with(b));
        let number = digits > 0 && (t[digits..].starts_with(". ") || t[digits..].starts_with(") "));
        if !(dot || number || t.is_empty()) { in_list = false; }
        if t.starts_with("```") { i += 1; while i < lines.len() && !lines[i].trim_start().starts_with("```") { body += &para("<w:pStyle w:val=\"Code\"/>", &format!("<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>", xml(lines[i]))); i += 1; } }
        else if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') { body += &para(&format!("<w:pStyle w:val=\"Heading{}\"/>", hashes.min(4)), &runs(t[hashes..].trim(), &mut links)); }
        else if t.contains('|') && lines.get(i + 1).is_some_and(|n| divider(n)) {
            let mut rows = vec![cells(t)];
            i += 2;
            while i < lines.len() && lines[i].contains('|') { rows.push(cells(lines[i])); i += 1; }
            i -= 1;
            let wide = rows.iter().map(Vec::len).max().unwrap_or(1);
            let side = |n: &str| format!("<w:{n} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>");
            body += &format!("<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>{}</w:tblBorders></w:tblPr><w:tblGrid>{}</w:tblGrid>", ["top", "left", "bottom", "right", "insideH", "insideV"].map(side).concat(), format!("<w:gridCol w:w=\"{}\"/>", 9000 / wide).repeat(wide));
            for (n, r) in rows.iter().enumerate() {
                body += "<w:tr>";
                for k in 0..wide { let c = r.get(k).map_or("", String::as_str); body += &format!("<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/>{}</w:tcPr>{}</w:tc>", 9000 / wide, if n == 0 { "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F2F2F2\"/>" } else { "" }, para("<w:spacing w:before=\"40\" w:after=\"40\"/>", &runs(&if n == 0 && !c.contains("**") && !c.is_empty() { format!("**{c}**") } else { c.into() }, &mut links))); }
                body += "</w:tr>";
            }
            body += "</w:tbl>";
            body += &para("", "");
        }
        else if dot || number {
            let level = ((l.len() - l.trim_start().len()) / 2).min(4);
            // Every new numbered list starts at 1 again.
            if number && (!in_list || (level == 0 && t.starts_with("1"))) { numbered += 1; }
            in_list = true;
            let id = if number { 1 + numbered.max(1) } else { 1 };
            let rest = if number { &t[digits + 2..] } else { &t[2..] };
            let rest = rest.strip_prefix("[ ] ").map(|r| format!("☐ {r}")).or_else(|| rest.strip_prefix("[x] ").map(|r| format!("☑ {r}"))).unwrap_or(rest.into());
            body += &para(&format!("<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{id}\"/></w:numPr><w:spacing w:after=\"60\"/>"), &runs(&rest, &mut links));
        }
        else if let Some(q) = t.strip_prefix('>') { body += &para("<w:pStyle w:val=\"Quote\"/>", &runs(q.trim(), &mut links)); }
        else if matches!(t, "---" | "***" | "___") { body += &para("<w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"BFBFBF\"/></w:pBdr>", ""); }
        else if !t.is_empty() {
            // Lines that follow each other are one paragraph; two spaces at the end keep the line.
            let mut inner = runs(t, &mut links);
            let own = |n: &str| { let n = n.trim(); n.is_empty() || n.starts_with(['#', '>', '|']) || n.starts_with("```") || ["- ", "* ", "+ "].iter().any(|b| n.starts_with(b)) || n.split_once(". ").is_some_and(|(d, _)| !d.is_empty() && d.len() < 4 && d.chars().all(|c| c.is_ascii_digit())) };
            while i + 1 < lines.len() && !own(lines[i + 1]) && !lines.get(i + 2).is_some_and(|n| divider(n)) { inner += if lines[i].ends_with("  ") { "<w:r><w:br/></w:r>" } else { "<w:r><w:t xml:space=\"preserve\"> </w:t></w:r>" }; i += 1; inner += &runs(lines[i].trim(), &mut links); }
            body += &para("", &inner);
        }
        i += 1;
    }
    let heads: String = [(1, 34), (2, 27), (3, 24), (4, 22)].iter().map(|(n, size)| format!("<w:style w:type=\"paragraph\" w:styleId=\"Heading{n}\"><w:name w:val=\"heading {n}\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"{}\" w:after=\"90\"/><w:outlineLvl w:val=\"{}\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/></w:rPr></w:style>", 340 - n * 40, n - 1)).collect();
    let level = |n: usize, fmt: &str, sign: &str, font: &str| format!("<w:lvl w:ilvl=\"{n}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{fmt}\"/><w:lvlText w:val=\"{sign}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"360\"/></w:pPr>{font}</w:lvl>", 500 + n * 400);
    let numbering = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:numbering xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:abstractNum w:abstractNumId=\"0\">{}</w:abstractNum><w:abstractNum w:abstractNumId=\"1\">{}</w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>{}</w:numbering>",
        (0..5).map(|n| level(n, "bullet", if n % 2 == 0 { "•" } else { "–" }, "")).collect::<String>(), (0..5).map(|n| level(n, "decimal", &format!("%{}.", n + 1), "")).collect::<String>(),
        (0..numbered.max(1)).map(|n| format!("<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"1\"/>{}</w:num>", n + 2, (0..5).map(|l| format!("<w:lvlOverride w:ilvl=\"{l}\"><w:startOverride w:val=\"1\"/></w:lvlOverride>")).collect::<String>())).collect::<String>());
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let rels = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"S1\" Type=\"{rel}/styles\" Target=\"styles.xml\"/><Relationship Id=\"N1\" Type=\"{rel}/numbering\" Target=\"numbering.xml\"/>{}</Relationships>", links.iter().enumerate().map(|(n, u)| format!("<Relationship Id=\"L{}\" Type=\"{rel}/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>", n + 1, xml(u))).collect::<String>());
    let doc = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"{rel}\"><w:body>{body}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1300\" w:right=\"1300\" w:bottom=\"1300\" w:left=\"1300\" w:header=\"700\" w:footer=\"700\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>");
    let kind = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let types = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"{kind}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{kind}.styles+xml\"/><Override PartName=\"/word/numbering.xml\" ContentType=\"{kind}.numbering+xml\"/></Types>");
    let top = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"D1\" Type=\"{rel}/officeDocument\" Target=\"word/document.xml\"/></Relationships>");
    let mut z = zip::ZipWriter::new(std::fs::File::create(dest)?);
    let failed = |_| Error::new("file", "The Word file could not be written.");
    for (name, text) in [("[Content_Types].xml", types), ("_rels/.rels", top), ("word/document.xml", doc), ("word/styles.xml", STYLES.replace('@', &heads)), ("word/numbering.xml", numbering), ("word/_rels/document.xml.rels", rels)] {
        z.start_file(name, zip::write::SimpleFileOptions::default()).map_err(failed)?;
        z.write_all(text.as_bytes())?;
    }
    z.finish().map_err(failed)?;
    Ok(())
}

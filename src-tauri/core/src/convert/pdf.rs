//! The written text of a PDF with its structure. A PDF only says where letters
//! stand, so headings, paragraphs and tables are recognised by size and position.

use super::docx::{line_start, table};
use lopdf::{Dictionary, Document, Object};
use std::collections::{BTreeMap, HashMap};

type Matrix = [f32; 6];
fn times(a: &Matrix, b: &Matrix) -> Matrix { [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3], a[4] * b[0] + a[5] * b[2] + b[4], a[4] * b[1] + a[5] * b[3] + b[5]] }

/// How wide the letters of a font are, in thousandths of its size.
struct Widths { two: bool, first: i64, list: Vec<f32>, wide: HashMap<i64, f32>, other: f32, bold: bool }
fn number(o: &Object) -> Option<f32> { o.as_float().ok() }
fn widths(d: &Document, f: &Dictionary) -> Widths {
    let list = |o: Option<&Object>| o.and_then(|o| d.dereference(o).ok()).and_then(|(_, o)| o.as_array().ok().cloned()).unwrap_or_default();
    let name = f.get(b"BaseFont").and_then(Object::as_name).map(|n| String::from_utf8_lossy(n).to_lowercase()).unwrap_or_default();
    let mut w = Widths { two: false, first: f.get(b"FirstChar").and_then(Object::as_i64).unwrap_or(0), list: list(f.get(b"Widths").ok()).iter().filter_map(number).collect(), wide: HashMap::new(), other: 500.0, bold: name.contains("bold") || name.contains("black") || name.contains("heavy") };
    if f.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Type0") {
        w.two = true;
        w.other = 1000.0;
        let below = list(f.get(b"DescendantFonts").ok());
        if let Some(c) = below.first().and_then(|o| d.dereference(o).ok()).and_then(|(_, o)| o.as_dict().ok()) {
            if let Some(n) = c.get(b"DW").ok().and_then(number) { w.other = n; }
            let l = list(c.get(b"W").ok());
            let mut i = 0;
            while i + 1 < l.len() {
                let (a, next) = (l[i].as_i64().unwrap_or(0), d.dereference(&l[i + 1]).map(|x| x.1).unwrap_or(&Object::Null));
                if let Ok(each) = next.as_array() { for (n, v) in each.iter().filter_map(number).enumerate() { w.wide.insert(a + n as i64, v); } i += 2; }
                else { if let (Ok(b), Some(v)) = (next.as_i64(), l.get(i + 2).and_then(number)) { for n in a..=b.min(a + 70_000) { w.wide.insert(n, v); } } i += 3; }
            }
        }
    }
    w
}
impl Widths {
    fn of(&self, b: &[u8]) -> (f32, usize) {
        if self.two { (b.chunks(2).map(|c| self.wide.get(&c.iter().fold(0, |a, x| a << 8 | *x as i64)).copied().unwrap_or(self.other)).sum(), b.len().div_ceil(2)) }
        else { (b.iter().map(|c| self.list.get((*c as i64 - self.first).max(0) as usize).copied().filter(|v| *v > 0.0).unwrap_or(self.other)).sum(), b.len()) }
    }
}

/// One line: its cells with where each begins, and how large the letters are.
struct Line { page: u32, y: f32, end: f32, size: f32, bold: bool, cells: Vec<(f32, String)> }
impl Line {
    fn text(&self) -> String { self.cells.iter().map(|c| c.1.trim()).filter(|c| !c.is_empty()).collect::<Vec<_>>().join("   ") }
    fn x(&self) -> f32 { self.cells.first().map_or(0.0, |c| c.0) }
}

fn page_lines(d: &Document, n: u32, id: lopdf::ObjectId, out: &mut Vec<Line>) {
    let Ok(fonts) = d.get_page_fonts(id) else { return };
    let known: BTreeMap<&[u8], _> = fonts.iter().filter_map(|(k, f)| Some((k.as_slice(), (f.get_font_encoding(d).ok()?, widths(d, f))))).collect();
    let Ok(content) = d.get_and_decode_page_content(id) else { return };
    const ONE: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let (mut ctm, mut saved, mut tm, mut lm): (Matrix, Vec<Matrix>, Matrix, Matrix) = (ONE, vec![], ONE, ONE);
    let (mut font, mut size, mut lead, mut char_gap, mut word_gap, mut stretch, mut rise) = (None, 0f32, 0f32, 0f32, 0f32, 1f32, 0f32);
    let start = out.len();
    for op in content.operations.iter() {
        let v: Vec<f32> = op.operands.iter().filter_map(number).collect();
        let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
        let mut show: Vec<&Object> = vec![];
        let mut down = |tm: &mut Matrix, x: f32, y: f32| { lm = times(&[1.0, 0.0, 0.0, 1.0, x, y], &lm); *tm = lm; };
        match op.operator.as_str() {
            "q" => saved.push(ctm),
            "Q" => ctm = saved.pop().unwrap_or(ONE),
            "cm" if v.len() == 6 => ctm = times(&[v[0], v[1], v[2], v[3], v[4], v[5]], &ctm),
            "BT" => { tm = ONE; lm = ONE; }
            "Tf" => { font = op.operands.first().and_then(|o| o.as_name().ok()).and_then(|n| known.get(n)); size = at(0); }
            "TL" => lead = at(0), "Tc" => char_gap = at(0), "Tw" => word_gap = at(0), "Tz" => stretch = at(0) / 100.0, "Ts" => rise = at(0),
            "Td" => down(&mut tm, at(0), at(1)),
            "TD" => { lead = -at(1); down(&mut tm, at(0), at(1)); }
            "Tm" if v.len() == 6 => { lm = [v[0], v[1], v[2], v[3], v[4], v[5]]; tm = lm; }
            "T*" => down(&mut tm, 0.0, -lead),
            "Tj" => show = op.operands.iter().collect(),
            "'" => { down(&mut tm, 0.0, -lead); show = op.operands.iter().collect(); }
            "\"" => { (word_gap, char_gap) = (at(0), at(1)); down(&mut tm, 0.0, -lead); show = op.operands.iter().skip(2).collect(); }
            "TJ" => show = op.operands.first().and_then(|o| o.as_array().ok()).map(|a| a.iter().collect()).unwrap_or_default(),
            _ => {}
        }
        let Some((code, wide)) = font else { continue };
        for o in show {
            if let Some(n) = number(o) { tm = times(&[1.0, 0.0, 0.0, 1.0, -n / 1000.0 * size * stretch, 0.0], &tm); continue; }
            let Ok(bytes) = o.as_str() else { continue };
            let text = Document::decode_text(code, bytes).unwrap_or_default();
            let (w, count) = wide.of(bytes);
            let place = times(&tm, &ctm);
            let (x, y, h) = (place[4], place[5], size * (place[2].powi(2) + place[3].powi(2)).sqrt());
            let step = (w / 1000.0 * size + count as f32 * char_gap + if wide.two { 0.0 } else { bytes.iter().filter(|b| **b == 32).count() as f32 * word_gap }) * stretch;
            tm = times(&[1.0, 0.0, 0.0, 1.0, step, 0.0], &tm);
            let end = times(&tm, &ctm)[4];
            let text: String = text.chars().filter(|c| !c.is_control() && *c != '\u{fffd}').map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
            if text.is_empty() || h < 1.0 { continue; }
            let same = out[start..].last().is_some_and(|l| (l.y - y).abs() < l.size.max(h) * 0.45 && x > l.end - h * 1.5);
            if !same {
                if text.trim().is_empty() { continue; }
                out.push(Line { page: n, y, end, size: h, bold: wide.bold, cells: vec![(x, text)] });
                continue;
            }
            let Some(l) = out.last_mut() else { continue };
            let gap = x - l.end;
            if text.trim().is_empty() { if let Some(c) = l.cells.last_mut() { if gap < h * 1.6 && !c.1.ends_with(' ') { c.1.push(' '); } } l.end = l.end.max(if gap < h { end } else { l.end }); continue; }
            if gap > h * 1.6 && rise == 0.0 { l.cells.push((x, text)); }
            else if let Some(c) = l.cells.last_mut() { if gap > h * 0.17 && !c.1.ends_with(' ') && !text.starts_with(' ') { c.1.push(' '); } c.1 += &text; }
            l.end = end;
            l.bold &= wide.bold;
            l.size = l.size.max(h);
        }
    }
}

const DOTS: &[char] = &['•', '●', '▪', '■', '◦', '○', '‣', '·', '\u{f0b7}', '\u{f0a7}', '➢', '✓'];
/// What makes a line a list item: its sign, and the words after it.
fn item(s: &str) -> Option<(String, &str)> {
    let t = s.trim_start();
    if let Some(r) = t.strip_prefix(DOTS) { return Some(("-".into(), r.trim_start())); }
    if let Some(r) = ["- ", "– ", "o  ", "o   "].iter().find_map(|b| t.strip_prefix(b)) { return Some(("-".into(), r.trim_start())); }
    let n = t.chars().take_while(char::is_ascii_digit).count();
    ((1..=2).contains(&n) && [". ", ") ", ".  "].iter().any(|b| t[n..].starts_with(b))).then(|| (format!("{}.", &t[..n]), t[n + 1..].trim_start()))
}

/// Markdown for the whole document. Empty if the PDF holds pictures only.
pub fn read(d: &Document, stop: &dyn Fn() -> bool) -> String {
    let mut lines = vec![];
    let pages = d.get_pages();
    for (n, id) in &pages { if stop() { break; } page_lines(d, *n, *id, &mut lines); }
    // What stands at the same place of most pages is a page header or number.
    if pages.len() > 2 {
        let mut often: HashMap<(String, i32), usize> = HashMap::new();
        let key = |l: &Line| (l.text().chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect::<String>(), l.y.round() as i32);
        for l in &lines { *often.entry(key(l)).or_default() += 1; }
        lines.retain(|l| often[&key(l)] * 2 <= pages.len());
    }
    // The size that most letters have is the size of ordinary text.
    let mut sizes: HashMap<i32, usize> = HashMap::new();
    for l in &lines { *sizes.entry((l.size * 2.0).round() as i32).or_default() += l.text().len(); }
    let body = sizes.iter().max_by_key(|(_, n)| **n).map_or(10.0, |(s, _)| *s as f32 / 2.0);
    let mut large: Vec<i32> = lines.iter().filter(|l| l.size > body * 1.13 && l.text().chars().count() < 140).map(|l| (l.size * 2.0).round() as i32).collect();
    large.sort_unstable_by(|a, b| b.cmp(a));
    large.dedup();
    let widest = lines.iter().map(|l| l.end - l.x()).fold(0.0, f32::max);

    // Each block, and whether it is an item of a dotted or of a numbered list.
    let mut out: Vec<(String, Option<bool>)> = vec![];
    let mut i = 0;
    while i < lines.len() {
        // Lines with cells below each other are a table.
        let below = |a: &Line, b: &Line| a.page == b.page && a.cells.len() > 1 && b.cells.len() > 1 && a.cells.len().abs_diff(b.cells.len()) < 2 && (a.y - b.y) > 0.0 && (a.y - b.y) < a.size * 4.0 && a.cells.iter().skip(1).any(|c| b.cells.iter().skip(1).any(|o| (c.0 - o.0).abs() < a.size));
        let mut e = i;
        while e + 1 < lines.len() && below(&lines[e], &lines[e + 1]) { e += 1; }
        if e > i {
            let mut starts: Vec<f32> = vec![];
            for (x, _) in lines[i..=e].iter().flat_map(|l| &l.cells) { if !starts.iter().any(|s| (s - x).abs() < body * 1.5) { starts.push(*x); } }
            starts.sort_by(f32::total_cmp);
            let rows: Vec<Vec<String>> = lines[i..=e].iter().map(|l| { let mut r = vec![String::new(); starts.len()]; for (x, t) in &l.cells { let k = starts.iter().position(|s| (s - x).abs() < body * 1.5).unwrap_or(0); if !r[k].is_empty() { r[k].push(' '); } r[k] += t.trim(); } r }).collect();
            out.push((table(&rows), None));
            i = e + 1;
            continue;
        }
        let l = &lines[i];
        let mut text = l.text();
        let level = large.iter().position(|s| *s == (l.size * 2.0).round() as i32).filter(|_| text.chars().count() < 140);
        let found = item(&text).map(|(m, r)| (m, r.to_string()));
        let list = found.is_some() && level.is_none();
        if let (true, Some((_, r))) = (list, &found) { text = r.clone(); }
        // A line that fills its width goes on in the next one.
        let (mut last, mut bold) = (i, l.bold);
        while let Some(n) = lines.get(last + 1) {
            let p = &lines[last];
            let near = (p.y - n.y) > 0.0 && (p.y - n.y) < p.size.max(n.size) * 1.75;
            let over = n.page == p.page + 1 && !p.text().ends_with(['.', '!', '?', ':']);
            let full = if level.is_some() { near } else { (p.end - p.x()) > widest * 0.72 || (list && p.end > widest * 0.72) };
            if n.cells.len() > 1 || p.cells.len() > 1 || (n.size - l.size).abs() > 0.6 || n.bold != l.bold || !(near || over) || !full || item(&n.text()).is_some() || (!list && level.is_none() && n.x() > p.x() + p.size * 1.2) { break; }
            let more = n.text();
            if text.ends_with('\u{ad}') { text.pop(); } else if !text.ends_with('-') { text.push(' '); }
            text += &more;
            bold &= n.bold;
            last += 1;
        }
        let text = text.replace('\u{ad}', "").split_whitespace().collect::<Vec<_>>().join(" ");
        i = last + 1;
        if text.is_empty() { continue; }
        out.push(match (level, found) {
            (Some(n), _) => (format!("{} {text}", "#".repeat(n.min(3) + 1)), None),
            (_, Some((m, _))) => (format!("{m} {text}"), Some(m == "-")),
            _ if bold && text.chars().count() < 160 => (format!("**{text}**"), None),
            _ => (line_start(&text), None),
        });
    }
    let mut md = String::new();
    for (i, (s, list)) in out.iter().enumerate() {
        if i > 0 { md += if list.is_some() && out[i - 1].1 == *list { "\n" } else { "\n\n" }; }
        md += s;
    }
    md
}

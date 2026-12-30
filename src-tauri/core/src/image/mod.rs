//! Image Studio: read, transform, compress to a target, and export copies.
//! Originals are only ever read. Every size reported comes from real encoded bytes.

use crate::{db::unique_path, Error, Result};
use fast_image_resize as fir;
use image::{metadata::Orientation, DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub const EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];
const MAX_PIXELS: u64 = 120_000_000;

#[derive(Serialize)]
pub struct Info {
    pub path: String,
    pub name: String,
    pub format: &'static str,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub has_alpha: bool,
    pub bit_depth: u8,
    pub dpi: Option<u32>,
    pub has_location: bool,
    pub metadata: Vec<(String, String)>,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Resize {
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// "exact" uses both numbers as given, "fit" keeps the shape inside the box,
    /// "percent" reads `width` as a percentage.
    #[serde(default)]
    pub mode: ResizeMode,
    #[serde(default)]
    pub enlarge: bool,
}
#[derive(Clone, Copy, Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ResizeMode { Exact, #[default] Fit, Percent }

#[derive(Clone, Deserialize)]
#[serde(default)]
pub struct Recipe {
    pub rotate: i32,
    pub flip_h: bool,
    pub flip_v: bool,
    pub crop: Option<Crop>,
    pub resize: Option<Resize>,
    /// None keeps the source format.
    pub format: Option<String>,
    pub quality: u8,
    pub lossless: bool,
    pub png_effort: u8,
    pub target_bytes: Option<u64>,
    pub allow_smaller: bool,
    pub keep_metadata: bool,
    pub dpi: Option<u16>,
    pub background: [u8; 3],
}
impl Default for Recipe {
    fn default() -> Self {
        Self { rotate: 0, flip_h: false, flip_v: false, crop: None, resize: None, format: None, quality: 82, lossless: false, png_effort: 2,
               target_bytes: None, allow_smaller: false, keep_metadata: false, dpi: None, background: [255; 3] }
    }
}

#[derive(Serialize, Clone)]
pub struct Outcome {
    pub format: &'static str,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub original_size: u64,
    pub quality: Option<u8>,
    pub target_met: Option<bool>,
    pub notes: Vec<String>,
}

struct Source {
    img: DynamicImage,
    icc: Option<Vec<u8>>,
    exif: Option<Vec<u8>>,
    format: ImageFormat,
    size: u64,
}

fn image_error(e: image::ImageError) -> Error {
    use image::ImageError::*;
    match e {
        IoError(e) => e.into(),
        Limits(_) => Error::new("too_large", "This image is too large to open safely."),
        Unsupported(_) => Error::new("unsupported", "This kind of image is not supported."),
        _ => Error::new("damaged", "This image is damaged or not a real image file."),
    }
}

pub fn format_name(f: ImageFormat) -> &'static str {
    match f {
        ImageFormat::Jpeg => "JPG",
        ImageFormat::Png => "PNG",
        ImageFormat::WebP => "WebP",
        ImageFormat::Bmp => "BMP",
        ImageFormat::Tiff => "TIFF",
        _ => "Other",
    }
}
fn parse_format(s: &str) -> Result<ImageFormat> {
    Ok(match s.to_lowercase().as_str() {
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "png" => ImageFormat::Png,
        "webp" => ImageFormat::WebP,
        "bmp" => ImageFormat::Bmp,
        "tif" | "tiff" => ImageFormat::Tiff,
        _ => return Err(Error::new("unsupported", "This output format is not supported.")),
    })
}
fn extension(f: ImageFormat) -> &'static str {
    match f { ImageFormat::Jpeg => "jpg", ImageFormat::Png => "png", ImageFormat::WebP => "webp", ImageFormat::Bmp => "bmp", _ => "tiff" }
}

/// The type is taken from the file's contents, never from its name.
fn decoder(path: &Path) -> Result<(ImageFormat, impl ImageDecoder)> {
    let mut reader = ImageReader::new(std::io::BufReader::new(std::fs::File::open(path)?)).with_guessed_format()?;
    let format = reader.format().filter(|f| format_name(*f) != "Other").ok_or_else(|| Error::new("unsupported", "This is not a supported image. Everpane opens JPG, PNG, WebP, BMP and TIFF."))?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(1 << 30);
    reader.limits(limits);
    let d = reader.into_decoder().map_err(image_error)?;
    let (w, h) = d.dimensions();
    if w as u64 * h as u64 > MAX_PIXELS {
        return Err(Error::new("too_large", format!("This image has {} megapixels. The limit is {}.", w as u64 * h as u64 / 1_000_000, MAX_PIXELS / 1_000_000)));
    }
    Ok((format, d))
}

fn swaps(o: Orientation) -> bool {
    matches!(o, Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH)
}

pub fn info(path: &Path) -> Result<Info> {
    let (format, mut d) = decoder(path)?;
    let (mut width, mut height) = d.dimensions();
    if swaps(d.orientation().map_err(image_error)?) {
        std::mem::swap(&mut width, &mut height);
    }
    let color = d.color_type();
    let mut metadata = vec![];
    let (mut dpi, mut has_location) = (header_dpi(path)?, false);
    let file = std::fs::File::open(path)?;
    if let Ok(exif) = exif::Reader::new().read_from_container(&mut std::io::BufReader::new(file)) {
        for f in exif.fields().filter(|f| f.ifd_num == exif::In::PRIMARY) {
            has_location |= f.tag == exif::Tag::GPSLatitude;
            if f.tag == exif::Tag::XResolution && dpi.is_none() {
                if let exif::Value::Rational(r) = &f.value { dpi = r.first().map(|r| r.to_f64().round() as u32).filter(|d| *d > 1); }
            }
            let v = f.display_value().with_unit(&exif).to_string();
            if v.len() <= 200 && !v.starts_with("0x") { metadata.push((f.tag.description().unwrap_or("Other").to_string(), v)); }
        }
    }
    Ok(Info {
        path: path.to_string_lossy().into(),
        name: path.file_name().unwrap_or_default().to_string_lossy().into(),
        format: format_name(format),
        width, height,
        size: std::fs::metadata(path)?.len(),
        has_alpha: color.has_alpha(),
        bit_depth: (color.bits_per_pixel() / color.channel_count() as u16) as u8,
        dpi, has_location, metadata,
    })
}

/// Print resolution from the JFIF header or the PNG pHYs chunk.
fn header_dpi(path: &Path) -> Result<Option<u32>> {
    use std::io::Read;
    let mut head = Vec::new();
    std::fs::File::open(path)?.take(4096).read_to_end(&mut head)?;
    let be = |s: &[u8]| s.iter().fold(0u32, |a, b| a << 8 | *b as u32);
    if head.len() > 18 && head[..4] == [0xff, 0xd8, 0xff, 0xe0] && &head[6..11] == b"JFIF\0" {
        let x = be(&head[14..16]);
        return Ok(match head[13] { 1 => Some(x), 2 => Some((x as f64 * 2.54).round() as u32), _ => None }.filter(|x| *x > 1));
    }
    if head.starts_with(b"\x89PNG") {
        if let Some(i) = head.windows(4).position(|w| w == b"pHYs").filter(|i| i + 13 <= head.len()) {
            if head[i + 12] == 1 { return Ok(Some((be(&head[i + 4..i + 8]) as f64 * 0.0254).round() as u32)); }
        }
    }
    Ok(None)
}

fn load(path: &Path) -> Result<Source> {
    let (format, mut d) = decoder(path)?;
    let orientation = d.orientation().map_err(image_error)?;
    let mut exif = d.exif_metadata().ok().flatten();
    if let Some(e) = &mut exif { let _ = Orientation::remove_from_exif_chunk(e); }
    // Pixels become 8-bit RGB, so only an RGB colour profile still describes them.
    let icc = d.icc_profile().ok().flatten().filter(|p| p.get(16..20) == Some(b"RGB "));
    let mut img = DynamicImage::from_decoder(d).map_err(image_error)?;
    img = if img.color().has_alpha() { DynamicImage::ImageRgba8(img.into_rgba8()) } else { DynamicImage::ImageRgb8(img.into_rgb8()) };
    img.apply_orientation(orientation);
    Ok(Source { img, icc, exif, format, size: std::fs::metadata(path)?.len() })
}

pub(crate) fn scaled(img: &DynamicImage, w: u32, h: u32) -> Result<DynamicImage> {
    if (img.width(), img.height()) == (w, h) { return Ok(img.clone()); }
    let mut out = DynamicImage::new(w, h, img.color());
    fir::Resizer::new()
        .resize(img, &mut out, &fir::ResizeOptions::new().resize_alg(fir::ResizeAlg::Convolution(fir::FilterType::Lanczos3)))
        .map_err(|e| Error::new("image", format!("The image could not be resized: {e}")))?;
    Ok(out)
}

fn target_dimensions(w: u32, h: u32, r: &Resize) -> Result<(u32, u32)> {
    let ratio = w as f64 / h as f64;
    let (nw, nh) = match r.mode {
        ResizeMode::Percent => { let p = r.width.unwrap_or(100) as f64 / 100.0; (w as f64 * p, h as f64 * p) }
        ResizeMode::Exact => match (r.width, r.height) {
            (Some(a), Some(b)) => (a as f64, b as f64),
            (Some(a), None) => (a as f64, a as f64 / ratio),
            (None, Some(b)) => (b as f64 * ratio, b as f64),
            _ => (w as f64, h as f64),
        },
        ResizeMode::Fit => {
            let s = (r.width.map_or(f64::MAX, |a| a as f64 / w as f64)).min(r.height.map_or(f64::MAX, |b| b as f64 / h as f64));
            let s = if s == f64::MAX || (s > 1.0 && !r.enlarge) { 1.0 } else { s };
            (w as f64 * s, h as f64 * s)
        }
    };
    let (nw, nh) = (nw.round().max(1.0), nh.round().max(1.0));
    if nw > 30_000.0 || nh > 30_000.0 || nw * nh > MAX_PIXELS as f64 {
        return Err(Error::invalid("The new dimensions are too large."));
    }
    Ok((nw as u32, nh as u32))
}

fn transform(mut img: DynamicImage, r: &Recipe) -> Result<DynamicImage> {
    img = match r.rotate.rem_euclid(360) { 90 => img.rotate90(), 180 => img.rotate180(), 270 => img.rotate270(), 0 => img, _ => return Err(Error::invalid("Images can be turned in steps of 90 degrees.")) };
    if r.flip_h { img = img.fliph(); }
    if r.flip_v { img = img.flipv(); }
    if let Some(c) = r.crop {
        if c.width == 0 || c.height == 0 || c.x.saturating_add(c.width) > img.width() || c.y.saturating_add(c.height) > img.height() {
            return Err(Error::invalid("The crop area is outside the image."));
        }
        img = img.crop_imm(c.x, c.y, c.width, c.height);
    }
    if let Some(s) = &r.resize {
        let (w, h) = target_dimensions(img.width(), img.height(), s)?;
        img = scaled(&img, w, h)?;
    }
    Ok(img)
}

fn flatten(img: DynamicImage, bg: [u8; 3]) -> DynamicImage {
    match img {
        DynamicImage::ImageRgba8(b) => {
            let (w, h) = b.dimensions();
            let mut out = Vec::with_capacity(w as usize * h as usize * 3);
            for p in b.pixels() {
                let a = p[3] as u32;
                for i in 0..3 { out.push(((p[i] as u32 * a + bg[i] as u32 * (255 - a) + 127) / 255) as u8); }
            }
            DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, out).expect("size matches"))
        }
        other => other,
    }
}

struct Extras<'a> { icc: Option<&'a [u8]>, exif: Option<&'a [u8]>, dpi: Option<u16> }

fn encode(img: &DynamicImage, format: ImageFormat, quality: u8, r: &Recipe, x: &Extras) -> Result<Vec<u8>> {
    let failed = |e: String| Error::new("image", format!("The image could not be saved: {e}"));
    let (w, h) = (img.width(), img.height());
    match format {
        ImageFormat::Jpeg => {
            use jpeg_encoder::{ColorType, Density, Encoder, SamplingFactor};
            if w > 65_535 || h > 65_535 { return Err(Error::invalid("JPG images can be at most 65,535 pixels wide or high.")); }
            let mut out = Vec::new();
            let mut e = Encoder::new(&mut out, quality.clamp(1, 100));
            e.set_progressive(true);
            e.set_optimized_huffman_tables(true);
            e.set_sampling_factor(if quality >= 90 { SamplingFactor::R_4_4_4 } else { SamplingFactor::R_4_2_0 });
            if let Some(d) = x.dpi { e.set_density(Density::Inch { x: d, y: d }); }
            if let Some(m) = x.exif.filter(|m| m.len() < 65_000) { e.add_app_segment(1, &[b"Exif\0\0", m].concat()).map_err(|e| failed(e.to_string()))?; }
            if let Some(p) = x.icc { e.add_icc_profile(p).map_err(|e| failed(e.to_string()))?; }
            e.encode(img.as_bytes(), w as u16, h as u16, ColorType::Rgb).map_err(|e| failed(e.to_string()))?;
            Ok(out)
        }
        ImageFormat::Png => {
            use oxipng::{BitDepth, ColorType, Options, RawImage};
            let color = if img.color().has_alpha() { ColorType::RGBA } else { ColorType::RGB { transparent_color: None } };
            let mut raw = RawImage::new(w, h, color, BitDepth::Eight, img.as_bytes().to_vec()).map_err(|e| failed(e.to_string()))?;
            if let Some(d) = x.dpi {
                let ppm = ((d as f64 / 0.0254).round() as u32).to_be_bytes();
                raw.add_png_chunk(*b"pHYs", [&ppm[..], &ppm[..], &[1]].concat());
            }
            if let Some(m) = x.exif { raw.add_png_chunk(*b"eXIf", m.to_vec()); }
            if let Some(p) = x.icc { raw.add_icc_profile(p); }
            raw.create_optimized_png(&Options::from_preset(r.png_effort.min(5))).map_err(|e| failed(e.to_string()))
        }
        ImageFormat::WebP => {
            if w > 16_383 || h > 16_383 { return Err(Error::invalid("WebP images can be at most 16,383 pixels wide or high.")); }
            let e = if img.color().has_alpha() { webp::Encoder::from_rgba(img.as_bytes(), w, h) } else { webp::Encoder::from_rgb(img.as_bytes(), w, h) };
            let out = if r.lossless { e.encode_simple(true, 75.0) } else { e.encode_simple(false, quality as f32) }.map_err(|e| failed(format!("{e:?}")))?;
            Ok(webp_with_extras(&out, w, h, img.color().has_alpha(), x))
        }
        ImageFormat::Bmp | ImageFormat::Tiff => {
            let mut out = Cursor::new(Vec::new());
            img.write_to(&mut out, format).map_err(image_error)?;
            Ok(out.into_inner())
        }
        _ => Err(Error::new("unsupported", "This output format is not supported.")),
    }
}

/// libwebp writes pixels only. Colour profile and metadata go in extra chunks.
fn webp_with_extras(data: &[u8], w: u32, h: u32, alpha: bool, x: &Extras) -> Vec<u8> {
    if x.icc.is_none() && x.exif.is_none() { return data.to_vec(); }
    let mut body = b"WEBP".to_vec();
    let mut chunk = |name: &[u8], d: &[u8]| {
        body.extend_from_slice(name);
        body.extend_from_slice(&(d.len() as u32).to_le_bytes());
        body.extend_from_slice(d);
        if d.len() % 2 == 1 { body.push(0); }
    };
    let flags = (x.icc.is_some() as u8) << 5 | (alpha as u8) << 4 | (x.exif.is_some() as u8) << 3;
    let mut head = vec![flags, 0, 0, 0];
    head.extend_from_slice(&(w - 1).to_le_bytes()[..3]);
    head.extend_from_slice(&(h - 1).to_le_bytes()[..3]);
    chunk(b"VP8X", &head);
    if let Some(p) = x.icc { chunk(b"ICCP", p); }
    let mut i = 12;
    while i + 8 <= data.len() {
        let len = u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]) as usize;
        let end = (i + 8 + len).min(data.len());
        if &data[i..i + 4] != b"VP8X" { chunk(&data[i..i + 4], &data[i + 8..end]); }
        i += 8 + len + len % 2;
    }
    if let Some(m) = x.exif { chunk(b"EXIF", m); }
    [b"RIFF", &(body.len() as u32).to_le_bytes()[..], &body].concat()
}

fn stop(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) { Err(Error::new("cancelled", "Cancelled.")) } else { Ok(()) }
}

/// Produces the finished file in memory.
pub fn render(path: &Path, r: &Recipe, cancel: &AtomicBool) -> Result<(Vec<u8>, Outcome)> {
    let src = load(path)?;
    stop(cancel)?;
    let format = r.format.as_deref().map(parse_format).transpose()?.unwrap_or(src.format);
    let mut notes = vec![];
    let mut img = transform(src.img, r)?;
    if matches!(format, ImageFormat::Jpeg | ImageFormat::Bmp) && img.color().has_alpha() {
        img = flatten(img, r.background);
        notes.push(format!("{} has no transparency, so a background colour was added.", format_name(format)));
    }
    stop(cancel)?;
    let x = Extras { icc: src.icc.as_deref(), exif: src.exif.as_deref().filter(|_| r.keep_metadata), dpi: r.dpi };
    if r.keep_metadata && x.exif.is_some() && matches!(format, ImageFormat::Bmp | ImageFormat::Tiff) {
        notes.push(format!("Photo details are not written to {} files.", format_name(format)));
    }
    let lossy = matches!(format, ImageFormat::Jpeg) || (format == ImageFormat::WebP && !r.lossless);
    let (bytes, quality, met) = match r.target_bytes {
        None => (encode(&img, format, r.quality, r, &x)?, r.quality, None),
        Some(t) => {
            let (b, q, small) = fit_target(&mut img, format, lossy, t.max(1), r, &x, cancel)?;
            if small { notes.push("The dimensions were reduced to get closer to the target size.".into()); }
            let met = b.len() as u64 <= t;
            if !met { notes.push(if lossy && !r.allow_smaller { "The target cannot be reached at these dimensions. Allow smaller dimensions or choose a larger target.".into() } else if !r.allow_smaller { format!("{} keeps every pixel exactly, so its size cannot be lowered further. Choose JPG or WebP, or allow smaller dimensions.", format_name(format)) } else { "The target is too small for this image.".to_string() }); }
            (b, q, Some(met))
        }
    };
    if bytes.len() as u64 >= src.size && r.target_bytes.is_none() && format == src.format && r.resize.is_none() && r.crop.is_none() {
        notes.push("The original is already smaller than this result.".into());
    }
    let out = Outcome { format: format_name(format), width: img.width(), height: img.height(), size: bytes.len() as u64, original_size: src.size, quality: lossy.then_some(quality), target_met: met, notes };
    Ok((bytes, out))
}

/// Finds the best quality that fits, then, only if allowed, smaller dimensions.
fn fit_target(img: &mut DynamicImage, format: ImageFormat, lossy: bool, target: u64, r: &Recipe, x: &Extras, cancel: &AtomicBool) -> Result<(Vec<u8>, u8, bool)> {
    let fits = |b: &[u8]| b.len() as u64 <= target;
    let floor = if r.allow_smaller { 45 } else { 5 };
    let search = |img: &DynamicImage| -> Result<(Vec<u8>, u8)> {
        let top = r.quality.clamp(floor, 100);
        let first = encode(img, format, top, r, x)?;
        if !lossy || fits(&first) { return Ok((first, top)); }
        let low = encode(img, format, floor, r, x)?;
        if !fits(&low) { return Ok((low, floor)); }
        let (mut best, mut lo, mut hi) = ((low, floor), floor, top);
        while hi - lo > 1 {
            stop(cancel)?;
            let mid = lo + (hi - lo) / 2;
            let b = encode(img, format, mid, r, x)?;
            if fits(&b) { lo = mid; best = (b, mid); } else { hi = mid; }
        }
        Ok(best)
    };
    let (mut bytes, mut q) = search(img)?;
    if fits(&bytes) || !r.allow_smaller { return Ok((bytes, q, false)); }
    let full = img.clone();
    let mut scale = 1.0f64;
    for _ in 0..10 {
        stop(cancel)?;
        scale *= ((target as f64 / bytes.len() as f64).sqrt() * 0.97).clamp(0.1, 0.95);
        let (w, h) = ((full.width() as f64 * scale).round() as u32, (full.height() as f64 * scale).round() as u32);
        if w < 16 || h < 16 { break; }
        *img = scaled(&full, w, h)?;
        (bytes, q) = search(img)?;
        if fits(&bytes) { break; }
    }
    Ok((bytes, q, true))
}

/// A screen-sized picture for the canvas. Returns bytes the web view can show.
pub fn preview(path: &Path, max: u32) -> Result<Vec<u8>> {
    let img = load(path)?.img;
    shown(img, max)
}
fn shown(mut img: DynamicImage, max: u32) -> Result<Vec<u8>> {
    let s = max as f64 / img.width().max(img.height()) as f64;
    if s < 1.0 { img = scaled(&img, ((img.width() as f64 * s) as u32).max(1), ((img.height() as f64 * s) as u32).max(1))?; }
    let x = Extras { icc: None, exif: None, dpi: None };
    if img.color().has_alpha() {
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, ImageFormat::Png).map_err(image_error)?;
        Ok(out.into_inner())
    } else {
        encode(&img, ImageFormat::Jpeg, 92, &Recipe::default(), &x)
    }
}
/// The web view cannot show TIFF, so that result is converted for display only.
pub fn displayable(bytes: Vec<u8>, format: &str) -> Result<Vec<u8>> {
    if format != "TIFF" { return Ok(bytes); }
    shown(image::load_from_memory(&bytes).map_err(image_error)?, 4096)
}

/// Writes a new file and never replaces one. An incomplete file is never left
/// under the final name.
pub fn save(source: &Path, bytes: &[u8], format: &str, dir: Option<&Path>, suffix: &str) -> Result<PathBuf> {
    let suffix: String = suffix.chars().filter(|c| !r#"\/:*?"<>|"#.contains(*c) && !c.is_control()).take(40).collect();
    let dir = dir.or(source.parent()).ok_or_else(|| Error::invalid("Choose a folder for the result."))?;
    if !dir.is_dir() { return Err(Error::new("file", "The output folder does not exist.")); }
    let stem = source.file_stem().unwrap_or_default().to_string_lossy();
    let dest = unique_path(&dir.join(format!("{stem}{suffix}.{}", extension(parse_format(format)?))));
    let part = dest.with_extension("everpane-part");
    let write = || -> Result<()> {
        let mut f = std::fs::File::create(&part)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    };
    if let Err(e) = write().and_then(|_| Ok(std::fs::rename(&part, &dest)?)) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn photo(w: u32, h: u32) -> DynamicImage {
        // Smooth shapes plus fine texture, so compression behaves like a photo.
        DynamicImage::ImageRgb8(image::RgbImage::from_fn(w, h, |x, y| {
            let n = (x.wrapping_mul(7919) ^ y.wrapping_mul(104_729)).wrapping_mul(2_654_435_761) >> 27;
            let a = ((x as f32 / 37.0).sin() * 60.0 + (y as f32 / 53.0).cos() * 60.0 + 110.0) as u32;
            image::Rgb([(a + n) as u8, (a / 2 + 60 + n) as u8, ((x * 255 / w) / 2 + n) as u8])
        }))
    }
    fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let (jpg, png) = (d.path().join("photo.jpg"), d.path().join("logo.png"));
        std::fs::write(&jpg, encode(&photo(1600, 1000), ImageFormat::Jpeg, 95, &Recipe::default(), &Extras { icc: None, exif: None, dpi: Some(300) }).unwrap()).unwrap();
        image::RgbaImage::from_fn(300, 200, |x, _| image::Rgba([200, 30, 60, if x < 150 { 0 } else { 255 }])).save(&png).unwrap();
        (d, jpg, png)
    }
    fn go(p: &Path, r: Recipe) -> (Vec<u8>, Outcome) { render(p, &r, &AtomicBool::new(false)).unwrap() }

    #[test]
    fn every_format_pair_round_trips() {
        let (d, jpg, png) = setup();
        for src in [&jpg, &png] {
            for f in ["jpg", "png", "webp", "bmp", "tiff"] {
                let (b, o) = go(src, Recipe { format: Some(f.into()), ..Default::default() });
                let saved = save(src, &b, f, None, "-out").unwrap();
                let i = info(&saved).unwrap();
                let s = info(src).unwrap();
                assert_eq!((i.width, i.height, i.size, i.format), (s.width, s.height, o.size, o.format), "{f}");
                go(&saved, Recipe { format: Some("png".into()), ..Default::default() });
                assert!(!displayable(b, o.format).unwrap().is_empty());
            }
        }
        assert!(std::fs::read_dir(d.path()).unwrap().all(|f| !f.unwrap().file_name().to_string_lossy().contains("part")));
    }

    #[test]
    fn target_size_is_met_or_reported_honestly() {
        let (_d, jpg, png) = setup();
        for (f, t) in [("jpg", 200_000), ("jpg", 100_000), ("webp", 100_000), ("webp", 50_000)] {
            let (b, o) = go(&jpg, Recipe { format: Some(f.into()), target_bytes: Some(t), quality: 95, ..Default::default() });
            assert_eq!(o.target_met, Some(b.len() as u64 <= t), "{f} {t}");
            assert!(o.target_met == Some(true) && b.len() as u64 > t * 7 / 10, "{f} {t}: {} q{:?}", b.len(), o.quality);
            assert_eq!((o.width, o.height), (1600, 1000));
        }
        let tiny = go(&jpg, Recipe { target_bytes: Some(4_000), ..Default::default() }).1;
        assert_eq!((tiny.target_met, tiny.width), (Some(false), 1600));
        let small = go(&jpg, Recipe { target_bytes: Some(4_000), allow_smaller: true, ..Default::default() }).1;
        assert!(small.target_met == Some(true) && small.width < 1600);
        let flat = go(&png, Recipe { target_bytes: Some(10), ..Default::default() }).1;
        assert_eq!(flat.target_met, Some(false));
    }

    #[test]
    fn transforms_have_the_right_shape() {
        let (_d, jpg, png) = setup();
        let dims = |r: Recipe| { let o = go(&jpg, r).1; (o.width, o.height) };
        let size = |width, height, mode, enlarge| Some(Resize { width, height, mode, enlarge });
        assert_eq!(dims(Recipe { rotate: 90, ..Default::default() }), (1000, 1600));
        assert_eq!(dims(Recipe { rotate: -90, crop: Some(Crop { x: 10, y: 20, width: 300, height: 200 }), ..Default::default() }), (300, 200));
        assert_eq!(dims(Recipe { resize: size(Some(800), Some(800), ResizeMode::Fit, false), ..Default::default() }), (800, 500));
        assert_eq!(dims(Recipe { resize: size(Some(5000), None, ResizeMode::Fit, false), ..Default::default() }), (1600, 1000));
        assert_eq!(dims(Recipe { resize: size(Some(50), None, ResizeMode::Percent, false), ..Default::default() }), (800, 500));
        assert_eq!(dims(Recipe { resize: size(Some(400), Some(400), ResizeMode::Exact, false), ..Default::default() }), (400, 400));
        assert!(render(&jpg, &Recipe { crop: Some(Crop { x: 1500, y: 0, width: 300, height: 10 }), ..Default::default() }, &AtomicBool::new(false)).is_err());
        // Transparent areas take the chosen background, not black.
        let b = go(&png, Recipe { format: Some("jpg".into()), background: [255, 255, 255], ..Default::default() }).0;
        assert!(image::load_from_memory(&b).unwrap().to_rgb8().get_pixel(10, 10).0.iter().all(|c| *c > 245));
    }

    #[test]
    fn originals_stay_untouched_and_names_never_clash() {
        let (d, jpg, _) = setup();
        let before = std::fs::read(&jpg).unwrap();
        let (b, o) = go(&jpg, Recipe::default());
        let names: Vec<_> = (0..3).map(|_| save(&jpg, &b, o.format, Some(d.path()), "").unwrap()).collect();
        assert_eq!(names[0].file_name().unwrap(), "photo (2).jpg");
        assert_eq!(names[2].file_name().unwrap(), "photo (4).jpg");
        assert_eq!(std::fs::read(&jpg).unwrap(), before);
        assert!(save(&jpg, &b, "jpg", None, r"..\..\evil").unwrap().parent() == jpg.parent());
    }

    #[test]
    fn profile_metadata_and_dpi() {
        let (d, jpg, _) = setup();
        assert_eq!(info(&jpg).unwrap().dpi, Some(300));
        let mut icc = vec![0u8; 200];
        icc[16..20].copy_from_slice(b"RGB ");
        // One EXIF tag: Orientation = 6 (turned right).
        let exif = [&b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0"[..]].concat();
        let p = d.path().join("turned.jpg");
        std::fs::write(&p, encode(&photo(400, 300), ImageFormat::Jpeg, 90, &Recipe::default(), &Extras { icc: Some(&icc), exif: Some(&exif), dpi: None }).unwrap()).unwrap();
        let i = info(&p).unwrap();
        assert_eq!((i.width, i.height), (300, 400), "camera rotation is applied");
        for f in ["jpg", "png", "webp"] {
            for keep in [true, false] {
                let (b, o) = go(&p, Recipe { format: Some(f.into()), keep_metadata: keep, ..Default::default() });
                let q = save(&p, &b, f, None, "-x").unwrap();
                let s = load(&q).unwrap();
                assert_eq!((o.width, o.height, s.img.width()), (300, 400, 300), "{f}: not turned twice");
                assert_eq!(s.icc.as_deref(), Some(&icc[..]), "{f}: colour profile kept");
                assert_eq!(s.exif.is_some(), keep, "{f}: metadata only when asked");
            }
        }
    }

    #[test]
    fn damaged_wrong_and_cancelled_files_fail_cleanly() {
        let (d, jpg, _) = setup();
        let bad = d.path().join("bad.jpg");
        std::fs::write(&bad, b"hello, this is text").unwrap();
        assert_eq!(info(&bad).err().unwrap().code, "unsupported");
        std::fs::write(&bad, &std::fs::read(&jpg).unwrap()[..200]).unwrap();
        assert!(render(&bad, &Recipe::default(), &AtomicBool::new(false)).is_err());
        assert_eq!(info(&d.path().join("none.png")).err().unwrap().code, "file");
        assert_eq!(render(&jpg, &Recipe::default(), &AtomicBool::new(true)).err().unwrap().code, "cancelled");
        // A wrong extension does not matter: the contents decide.
        let odd = d.path().join("really-a-jpg.png");
        std::fs::copy(&jpg, &odd).unwrap();
        assert_eq!(info(&odd).unwrap().format, "JPG");
    }
}

//! Morph çekirdeği: dosya türünü algılar, uygun tarifleri listeler, dönüştürür.
//! Yeni format: `recipes_for` içine tarif + `run_recipe` içine kol. Ya da kodsuz: `tarifler/*.toml`.

mod archive;
mod data;
pub mod engines;
mod ff;
mod font;
mod img;
mod mesh;
mod office;
mod pdf;
pub mod user;

pub use img::thumbnail_png;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub type Result<T> = std::result::Result<T, String>;

// ---------- dil ----------
static EN: AtomicBool = AtomicBool::new(false);
pub fn set_english(on: bool) { EN.store(on, Ordering::Relaxed) }
pub(crate) fn t(tr: &str, en: &str) -> String { if EN.load(Ordering::Relaxed) { en.into() } else { tr.into() } }

// ---------- ayarlar / iş bağlamı ----------
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    pub quality: u8,              // 1-100
    pub max_size: Option<u32>,    // resim/video uzun kenar (px)
    pub target_mb: Option<f32>,   // video hedef boyut
    pub trim_start: Option<f64>,  // sn
    pub trim_end: Option<f64>,    // sn
    pub gif_fps: u32,
    pub gif_width: u32,
    pub out_dir: Option<PathBuf>, // boşsa kaynağın yanı
}
impl Default for Options {
    fn default() -> Self {
        Self { quality: 90, max_size: None, target_mb: None, trim_start: None, trim_end: None,
               gif_fps: 12, gif_width: 480, out_dir: None }
    }
}

/// İlerleme (0..1) bildirimi ve iptal bayrağı.
#[derive(Clone)]
pub struct Ctx {
    pub progress: Arc<dyn Fn(f32) + Send + Sync>,
    pub cancel: Arc<AtomicBool>,
}
impl Ctx {
    pub fn silent() -> Self { Self { progress: Arc::new(|_| {}), cancel: Arc::new(AtomicBool::new(false)) } }
    pub(crate) fn cancelled(&self) -> bool { self.cancel.load(Ordering::Relaxed) }
    pub(crate) fn check(&self) -> Result<()> { if self.cancelled() { Err(t("İptal edildi", "Cancelled")) } else { Ok(()) } }
}

// ---------- türler ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Image, Video, Audio, Subtitle, Document, Office, Ebook, Pdf, Model, Data, Font, Archive, Folder, Other }

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Recipe {
    pub id: String,
    pub label: String,
    pub ext: String, // "" = klasör
}

pub(crate) const IMAGES: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "gif", "ico", "tiff", "tif", "tga", "avif", "qoi",
    "psd", "svg", "jxl", "heic", "heif", "cr2", "cr3", "nef", "arw", "dng", "orf", "rw2", "raf", "dds", "exr", "hdr", "pnm"];
const VIDEOS: &[&str] = &["mp4", "mkv", "mov", "avi", "webm", "flv", "wmv", "m4v", "mpg", "mpeg", "3gp", "ts"];
const AUDIOS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma", "aiff"];
const SUBS: &[&str] = &["srt", "vtt", "ass", "ssa"];
const DOCS: &[&str] = &["md", "markdown", "html", "htm", "tex", "rst", "org", "txt"];
const OFFICE: &[&str] = &["docx", "doc", "odt", "rtf", "xlsx", "xls", "ods", "pptx", "ppt", "odp"];
const EBOOKS: &[&str] = &["epub", "mobi", "azw3", "fb2"];
const MODELS: &[&str] = &["obj", "stl", "ply", "gltf", "glb", "fbx"];
const DATA: &[&str] = &["json", "yaml", "yml", "toml", "csv"];
const FONTS: &[&str] = &["ttf", "otf", "woff"];
const ARCHIVES: &[&str] = &["zip", "7z", "tar", "gz", "tgz"];

/// Sağ tık menüsü için bilinen tüm uzantılar.
pub fn known_exts() -> Vec<&'static str> {
    [IMAGES, VIDEOS, AUDIOS, SUBS, DOCS, OFFICE, EBOOKS, MODELS, DATA, FONTS, ARCHIVES].concat().into_iter().chain(["pdf"]).collect()
}

pub(crate) fn ext_of(p: &Path) -> String {
    let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    if name.ends_with(".tar.gz") { return "tgz".into(); }
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

fn kind_of_ext(e: &str) -> Kind {
    let has = |l: &[&str]| l.contains(&e);
    if has(IMAGES) { Kind::Image } else if has(VIDEOS) { Kind::Video } else if has(AUDIOS) { Kind::Audio }
    else if has(SUBS) { Kind::Subtitle } else if has(DOCS) { Kind::Document } else if has(OFFICE) { Kind::Office }
    else if has(EBOOKS) { Kind::Ebook } else if e == "pdf" { Kind::Pdf } else if has(MODELS) { Kind::Model }
    else if has(DATA) { Kind::Data } else if has(FONTS) { Kind::Font } else if has(ARCHIVES) { Kind::Archive }
    else { Kind::Other }
}

/// Uzantıya güvenme: dosyanın ilk baytlarına bak. Yanlış/eksik uzantıyı düzeltir.
pub fn real_ext(p: &Path) -> String {
    let e = ext_of(p);
    if p.is_dir() { return e; }
    let magic = infer::get_from_path(p).ok().flatten().map(|t| t.extension().to_string());
    match magic {
        // kapsayıcı formatlar (docx/epub = zip, m4a = mp4…) uzantıyı korur
        Some(m) if matches!(m.as_str(), "zip" | "xml" | "html" | "gz" | "mp4" | "mkv" | "webm" | "mov" | "m4v" | "avi" | "mpg") && kind_of_ext(&e) != Kind::Other => e,
        Some(m) => {
            let m = match m.as_str() { "jpeg" => "jpg".to_string(), "tif" => "tiff".into(), x => x.into() };
            if kind_of_ext(&m) != Kind::Other { m } else { e }
        }
        None => e,
    }
}

pub fn detect(p: &Path) -> Kind {
    if p.is_dir() { Kind::Folder } else { kind_of_ext(&real_ext(p)) }
}

fn r(id: &str, label: &str, ext: &str) -> Recipe { Recipe { id: id.into(), label: label.into(), ext: ext.into() } }

/// Bu dosya için anlamlı olan tüm tarifler. Anlamsız dönüşüm gösterilmez.
pub fn recipes_for(p: &Path) -> Vec<Recipe> {
    let own = real_ext(p);
    let same = |x: &str| own == x || matches!((own.as_str(), x), ("jpeg", "jpg") | ("tif", "tiff") | ("htm", "html")
        | ("markdown", "md") | ("yml", "yaml") | ("heif", "heic"));
    let mut v = Vec::new();
    let each = |v: &mut Vec<Recipe>, pre: &str, list: &[(&str, &str)]| {
        for (x, l) in list { if !same(x) { v.push(r(&format!("{pre}:{x}"), l, x)); } }
    };
    match detect(p) {
        Kind::Image => {
            each(&mut v, "img", &[("png", "PNG"), ("jpg", "JPG"), ("webp", "WEBP"), ("avif", "AVIF"), ("bmp", "BMP"),
                ("gif", "GIF"), ("ico", "ICO"), ("tiff", "TIFF"), ("qoi", "QOI")]);
            v.push(r("pdf:image", "PDF", "pdf"));
        }
        Kind::Video => {
            each(&mut v, "ff", &[("mp4", "MP4"), ("mkv", "MKV"), ("webm", "WEBM"), ("mov", "MOV"), ("avi", "AVI")]);
            v.push(r("ff:mp3", &t("MP3 (sesi çıkar)", "MP3 (audio)"), "mp3"));
            v.push(r("ff:wav", &t("WAV (sesi çıkar)", "WAV (audio)"), "wav"));
            v.push(r("gif:video", "GIF", "gif"));
            v.push(r("ff:srt", &t("SRT (altyazıyı çıkar)", "SRT (subtitles)"), "srt"));
        }
        Kind::Audio => each(&mut v, "ff", &[("mp3", "MP3"), ("wav", "WAV"), ("flac", "FLAC"), ("ogg", "OGG"),
            ("m4a", "M4A"), ("opus", "OPUS"), ("aiff", "AIFF")]),
        Kind::Subtitle => each(&mut v, "ff", &[("srt", "SRT"), ("vtt", "VTT"), ("ass", "ASS")]),
        Kind::Document => {
            each(&mut v, "doc", &[("docx", "Word (DOCX)"), ("odt", "ODT"), ("md", "Markdown"), ("html", "HTML"),
                ("epub", "EPUB"), ("rtf", "RTF"), ("txt", "TXT")]);
            v.push(r("lo:pdf", "PDF", "pdf"));
        }
        Kind::Office => {
            let calc = matches!(own.as_str(), "xlsx" | "xls" | "ods");
            let impress = matches!(own.as_str(), "pptx" | "ppt" | "odp");
            v.push(r("lo:pdf", "PDF", "pdf"));
            if calc { each(&mut v, "lo", &[("xlsx", "Excel (XLSX)"), ("ods", "ODS"), ("csv", "CSV")]); }
            else if impress { each(&mut v, "lo", &[("pptx", "PowerPoint (PPTX)"), ("odp", "ODP")]); }
            else {
                each(&mut v, "lo", &[("docx", "Word (DOCX)"), ("odt", "ODT"), ("rtf", "RTF")]);
                if own != "doc" { each(&mut v, "doc", &[("md", "Markdown"), ("html", "HTML"), ("epub", "EPUB"), ("txt", "TXT")]); }
            }
        }
        Kind::Ebook => {
            each(&mut v, "ebook", &[("epub", "EPUB"), ("mobi", "MOBI"), ("azw3", "AZW3 (Kindle)"), ("fb2", "FB2")]);
            v.push(r("ebook:pdf", "PDF", "pdf"));
        }
        Kind::Pdf => {
            v.push(r("pdfin:png", &t("PNG (her sayfa)", "PNG (each page)"), ""));
            v.push(r("pdfin:jpg", &t("JPG (her sayfa)", "JPG (each page)"), ""));
            v.push(r("pdfin:txt", &t("TXT (metni çıkar)", "TXT (text)"), "txt"));
            v.push(r("lo:docx", "Word (DOCX)", "docx"));
        }
        Kind::Model => each(&mut v, "mesh", &[("obj", "OBJ"), ("stl", "STL"), ("ply", "PLY"), ("glb", "GLB")]),
        Kind::Data => {
            each(&mut v, "data", &[("json", "JSON"), ("yaml", "YAML"), ("toml", "TOML"), ("csv", "CSV")]);
        }
        Kind::Font => {
            if own == "woff" { v.push(r("font:sfnt", "TTF/OTF", "ttf")); } else { v.push(r("font:woff", "WOFF", "woff")); }
        }
        Kind::Archive => {
            v.push(r("unpack", &t("Klasöre çıkar", "Extract to folder"), ""));
            if own != "zip" { v.push(r("repack:zip", "ZIP", "zip")); }
            if own != "7z" { v.push(r("repack:7z", "7Z", "7z")); }
            v.push(r("repack:tgz", "TAR.GZ", "tar.gz"));
            if cfg!(windows) { v.push(r("sfx", &t("EXE (kendini açan)", "EXE (self-extracting)"), "exe")); }
            v.push(r("pdf:archive", &t("PDF (içindeki resimler)", "PDF (images inside)"), "pdf"));
        }
        Kind::Folder => {
            v.push(r("pack:zip", "ZIP", "zip"));
            v.push(r("pack:7z", "7Z", "7z"));
            v.push(r("pack:tgz", "TAR.GZ", "tar.gz"));
            if cfg!(windows) { v.push(r("sfx", &t("EXE (kendini açan)", "EXE (self-extracting)"), "exe")); }
            v.push(r("pdf:folder", &t("PDF (içindeki resimler)", "PDF (images inside)"), "pdf"));
            v.push(r("vid:folder", &t("MP4 (fotoğraf slaytı)", "MP4 (photo slideshow)"), "mp4"));
        }
        Kind::Other => {}
    }
    v.extend(user::recipes_for(&own));
    if !matches!(detect(p), Kind::Folder | Kind::Archive) {
        v.push(r("pack:zip", "ZIP", "zip"));
    }
    v
}

/// Ortak tarifler (çoklu seçimde: hepsinde olanlar).
pub fn common_recipes(paths: &[PathBuf]) -> Vec<Recipe> {
    let mut it = paths.iter();
    let Some(first) = it.next() else { return vec![] };
    let mut v = recipes_for(first);
    for p in it {
        let ids: Vec<String> = recipes_for(p).into_iter().map(|r| r.id).collect();
        v.retain(|r| ids.contains(&r.id));
    }
    v
}

/// Orijinale dokunmadan kopya üretir. Önce geçici dosyaya yazar, başarılıysa gerçek adına taşır.
pub fn convert(src: &Path, recipe_id: &str, opt: &Options, ctx: &Ctx) -> Result<PathBuf> {
    let recipe = recipes_for(src).into_iter().find(|r| r.id == recipe_id)
        .ok_or_else(|| t("Bu dosya için bu dönüşüm yok", "This conversion isn't available for this file"))?;
    let dir = opt.out_dir.clone().filter(|d| d.is_dir())
        .unwrap_or_else(|| src.parent().unwrap_or(Path::new(".")).to_path_buf());
    let final_out = unique_out(&dir, src, &recipe.ext);
    let out = temp_of(&final_out);
    (ctx.progress)(0.0);
    let res = run_recipe(src, &out, recipe_id, opt, ctx);
    let ok = res.is_ok() && out.exists()
        && (out.is_dir() || fs::metadata(&out).map(|m| m.len() > 0).unwrap_or(false));
    if !ok {
        let _ = if out.is_dir() { fs::remove_dir_all(&out) } else { fs::remove_file(&out) };
        return Err(friendly(&res.err().unwrap_or_else(|| t("Çıktı boş oluştu", "Output was empty"))));
    }
    fs::rename(&out, &final_out).map_err(e)?;
    (ctx.progress)(1.0);
    Ok(final_out)
}

fn run_recipe(src: &Path, out: &Path, id: &str, opt: &Options, ctx: &Ctx) -> Result<()> {
    let (kind, arg) = id.split_once(':').unwrap_or((id, ""));
    match kind {
        "img" => img::convert(src, out, arg, opt),
        "pdf" => {
            let imgs = match arg {
                "image" => vec![img::open(src)?],
                "archive" => archive::images_in(src, ctx)?,
                _ => img::images_in_folder(src, ctx)?,
            };
            if imgs.is_empty() { return Err(t("İçinde resim bulunamadı", "No images found inside")); }
            pdf::write_images(&imgs, out, opt.quality)
        }
        "pdfin" => pdf::from_pdf(src, out, arg, ctx),
        "ff" => ff::convert(src, out, arg, opt, ctx),
        "gif" => ff::gif(src, out, opt, ctx),
        "vid" => ff::slideshow(src, out, ctx),
        "doc" => {
            let to = match arg { "md" => "gfm", "txt" => "plain", x => x };
            engines::run("pandoc", &[s(src)?, "-t", to, "-s", "-o", s(out)?], ctx)
        }
        "lo" => office::convert(src, out, arg, ctx),
        "ebook" => engines::run("ebook-convert", &[s(src)?, s(out)?], ctx),
        "mesh" => mesh::write(&mesh::read(src)?, out, arg),
        "data" => data::convert(src, out, arg),
        "font" => font::convert(src, out),
        "pack" => archive::pack(src, out, arg, ctx),
        "repack" => archive::repack(src, out, arg, ctx),
        "unpack" => archive::unpack(src, out, ctx),
        "sfx" => archive::sfx(src, out, ctx),
        "user" => user::run(src, out, arg, ctx),
        _ => Err(t("Bilinmeyen tarif", "Unknown recipe")),
    }
}

pub(crate) fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }
pub(crate) fn s(p: &Path) -> Result<&str> { p.to_str().ok_or_else(|| t("Dosya yolu okunamadı", "Can't read path")) }

/// "foto.webp" varsa "foto (1).webp" yapar; hiçbir dosyanın üstüne yazılmaz.
fn unique_out(dir: &Path, src: &Path, ext: &str) -> PathBuf {
    let name = src.file_name().and_then(|x| x.to_str()).unwrap_or("dosya");
    let stem = if name.to_lowercase().ends_with(".tar.gz") { &name[..name.len() - 7] }
        else { src.file_stem().and_then(|x| x.to_str()).unwrap_or("dosya") };
    let make = |n: u32| {
        let base = if n == 0 { stem.to_string() } else { format!("{stem} ({n})") };
        dir.join(if ext.is_empty() { base } else { format!("{base}.{ext}") })
    };
    (0..).map(make).find(|p| !p.exists() && p != src).unwrap()
}

fn temp_of(p: &Path) -> PathBuf {
    let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("cikti");
    let (stem, ext) = match name.split_once('.') { Some((a, b)) if p.extension().is_some() => (a, format!(".{b}")), _ => (name, String::new()) };
    p.with_file_name(format!(".{stem}.morph-tmp{ext}"))
}

/// Teknik hataları anlaşılır cümleye çevirir; ayrıntıyı alta ekler.
pub fn friendly(err: &str) -> String {
    let low = err.to_lowercase();
    let msg = if err.starts_with("NEED:") { return err.to_string() }
        else if low.contains("iptal") || low.contains("cancel") { return err.to_string() }
        else if low.contains("permission denied") || low.contains("erişim engellendi") || low.contains("access is denied") {
            t("Dosyaya erişilemedi. Başka bir programda açık olabilir.", "Couldn't access the file. It may be open in another program.") }
        else if low.contains("no space") { t("Diskte yer kalmadı.", "Disk is full.") }
        else if low.contains("invalid data") || low.contains("format error") || low.contains("unsupported") || low.contains("decod") || low.contains("corrupt") || low.contains("bozuk") {
            t("Dosya bozuk ya da bu formatın bu türü desteklenmiyor.", "The file is damaged or this variant isn't supported.") }
        else if low.contains("does not contain any stream") || low.contains("matches no streams") || low.contains("output file is empty") {
            t("Dosyada çevrilecek içerik yok (ör. videoda ses ya da altyazı yok).", "Nothing to convert (e.g. the video has no audio or subtitles).") }
        else { return err.lines().next().unwrap_or(err).chars().take(300).collect() };
    let detail: String = err.lines().last().unwrap_or("").chars().take(200).collect();
    if detail.is_empty() || detail == msg { msg } else { format!("{msg}\n({detail})") }
}

#[cfg(test)]
mod tests;

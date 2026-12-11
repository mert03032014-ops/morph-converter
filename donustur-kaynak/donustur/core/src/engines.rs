//! Harici motorlar (FFmpeg, Pandoc, PDFium, LibreOffice, Calibre).
//! İndirilebilenler ilk ihtiyaçta otomatik indirilir; kurulum gerektirenler için bağlantı verilir.

use crate::{e, t, Ctx, Result};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub struct Engine {
    pub name: &'static str,
    pub title: &'static str,
    pub file: &'static str,              // Windows'taki dosya adı
    pub url: Option<&'static str>,       // otomatik indirme (Windows)
    pub inner: &'static str,             // arşiv içindeki yol sonu
    pub install_hint: Option<&'static str>,
    pub known_dirs: &'static [&'static str],
}

pub const ENGINES: &[Engine] = &[
    Engine { name: "ffmpeg", title: "FFmpeg (video/ses)", file: "ffmpeg.exe",
        url: Some("https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"),
        inner: "bin/ffmpeg.exe", install_hint: Some("https://ffmpeg.org/download.html"), known_dirs: &[] },
    Engine { name: "pandoc", title: "Pandoc (belgeler)", file: "pandoc.exe",
        url: Some("https://github.com/jgm/pandoc/releases/download/3.6.4/pandoc-3.6.4-windows-x86_64.zip"),
        inner: "pandoc.exe", install_hint: Some("https://pandoc.org/installing.html"), known_dirs: &[] },
    Engine { name: "pdfium", title: "PDFium (PDF okuma)", file: "pdfium.dll",
        url: Some("https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz"),
        inner: "bin/pdfium.dll", install_hint: Some("https://github.com/bblanchon/pdfium-binaries/releases"), known_dirs: &[] },
    Engine { name: "soffice", title: "LibreOffice (Office/PDF)", file: "soffice.exe", url: None, inner: "",
        install_hint: Some("https://www.libreoffice.org/download/"),
        known_dirs: &[r"C:\Program Files\LibreOffice\program", r"C:\Program Files (x86)\LibreOffice\program",
            "/Applications/LibreOffice.app/Contents/MacOS"] },
    Engine { name: "ebook-convert", title: "Calibre (e-kitap)", file: "ebook-convert.exe", url: None, inner: "",
        install_hint: Some("https://calibre-ebook.com/download"),
        known_dirs: &[r"C:\Program Files\Calibre2", r"C:\Program Files (x86)\Calibre2", "/Applications/calibre.app/Contents/MacOS"] },
];

fn engine(name: &str) -> Option<&'static Engine> { ENGINES.iter().find(|x| x.name == name) }

/// İndirilen motorların klasörü: %LOCALAPPDATA%\Donustur\engines (ya da ~/.local/share/donustur/engines)
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("Donustur").join("engines")
}

fn exe_dir() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(Path::to_path_buf) }

/// Motoru bul: program/bin → indirilenler → bilinen kurulum klasörleri → PATH.
pub fn find(name: &str) -> Option<PathBuf> {
    let en = engine(name);
    let file = match en {
        Some(x) if cfg!(windows) => x.file.to_string(),
        Some(x) if x.name == "pdfium" => if cfg!(target_os = "macos") { "libpdfium.dylib".into() } else { "libpdfium.so".into() },
        Some(x) => x.file.trim_end_matches(".exe").into(),
        None => name.into(),
    };
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Some(d) = exe_dir() { cands.push(d.join("bin").join(&file)); cands.push(d.join(&file)); }
    cands.push(data_dir().join(&file));
    if let Some(en) = en { for d in en.known_dirs { cands.push(Path::new(d).join(&file)); } }
    if let Some(p) = cands.into_iter().find(|p| p.exists()) { return Some(p); }
    // PATH
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(&file)).find(|p| p.exists())
        .or_else(|| if name == "pdfium" { None } else {
            // .dll değilse uzantısız dene (Linux/mac)
            std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.exists()) })
}

#[derive(serde::Serialize)]
pub struct Status { pub name: String, pub title: String, pub ready: bool, pub auto: bool, pub link: Option<String> }

pub fn status() -> Vec<Status> {
    ENGINES.iter().map(|x| Status {
        name: x.name.into(), title: x.title.into(), ready: find(x.name).is_some(),
        auto: x.url.is_some() && cfg!(windows), link: x.install_hint.map(String::from),
    }).collect()
}

/// Gerekirse indirir; yolunu döndürür. Kurulum gerektirenlerde "NEED:ad|bağlantı" hatası verir.
pub fn ensure(name: &str, ctx: &Ctx) -> Result<PathBuf> {
    if let Some(p) = find(name) { return Ok(p); }
    let en = engine(name).ok_or_else(|| format!("{name} bulunamadı"))?;
    match en.url {
        Some(url) if cfg!(windows) => { download(en, url, ctx)?; find(name).ok_or_else(|| t("İndirilen motor bulunamadı", "Downloaded engine missing")) }
        _ => Err(format!("NEED:{}|{}", en.title, en.install_hint.unwrap_or(""))),
    }
}

fn download(en: &Engine, url: &str, ctx: &Ctx) -> Result<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(e)?;
    let resp = ureq::get(url).call().map_err(|x| t(&format!("İndirilemedi: {x}"), &format!("Download failed: {x}")))?;
    let total: f32 = resp.header("Content-Length").and_then(|x| x.parse().ok()).unwrap_or(0.0);
    let mut buf = Vec::new();
    let mut rd = resp.into_reader();
    let mut chunk = vec![0u8; 1 << 16];
    loop {
        ctx.check()?;
        let n = rd.read(&mut chunk).map_err(e)?;
        if n == 0 { break; }
        buf.extend_from_slice(&chunk[..n]);
        if total > 0.0 { (ctx.progress)(buf.len() as f32 / total * 0.99); }
    }
    let target = dir.join(en.file);
    let want = |p: &str| p.replace('\\', "/").ends_with(en.inner);
    if url.ends_with(".zip") {
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(buf)).map_err(e)?;
        let name = z.file_names().find(|n| want(n)).map(String::from).ok_or("Arşivde dosya yok")?;
        let mut f = z.by_name(&name).map_err(e)?;
        let mut out = std::fs::File::create(&target).map_err(e)?;
        std::io::copy(&mut f, &mut out).map_err(e)?;
    } else {
        let mut a = tar::Archive::new(flate2::read::GzDecoder::new(std::io::Cursor::new(buf)));
        for ent in a.entries().map_err(e)? {
            let mut ent = ent.map_err(e)?;
            if want(&ent.path().map_err(e)?.to_string_lossy()) { ent.unpack(&target).map_err(e)?; break; }
        }
    }
    if target.exists() { Ok(()) } else { Err(t("İndirilen arşivde motor bulunamadı", "Engine not found in download")) }
}

pub(crate) fn command(exe: &Path) -> Command {
    let mut c = Command::new(exe);
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } // konsol açma
    c
}

/// Motoru çalıştırır; iptal edilirse süreci öldürür.
pub fn run(name: &str, args: &[&str], ctx: &Ctx) -> Result<()> {
    let exe = ensure(name, ctx)?;
    let child = command(&exe).args(args).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()
        .map_err(|x| format!("{name}: {x}"))?;
    wait(child, ctx)
}

pub(crate) fn wait(mut child: Child, ctx: &Ctx) -> Result<()> {
    let mut err = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(x) = err.as_mut() { let _ = x.read_to_string(&mut s); }
        s
    });
    loop {
        if ctx.cancelled() { let _ = child.kill(); let _ = child.wait(); return ctx.check(); }
        if let Some(st) = child.try_wait().map_err(e)? {
            let msg = reader.join().unwrap_or_default();
            return if st.success() { Ok(()) } else { Err(msg.trim().to_string()) };
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
}

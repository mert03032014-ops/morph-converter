// Windows'ta arkada konsol penceresi açılmasın
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod shell;

use morph_core::{self as core, Ctx, Options};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{Emitter, State};

/// GitHub deposu. Güncelleme kontrolü bu deponun son sürümüne bakar.
pub const REPO: &str = "mert03032014-ops/morph-converter";

#[derive(Default)]
struct Cancel(Arc<AtomicBool>);

fn to_paths(v: &[String]) -> Vec<PathBuf> { v.iter().map(PathBuf::from).collect() }

#[tauri::command]
fn recipes(files: Vec<String>) -> Vec<core::Recipe> { core::common_recipes(&to_paths(&files)) }

#[tauri::command]
fn set_lang(en: bool) { core::set_english(en) }

#[derive(serde::Serialize, Clone)]
struct Progress { index: usize, total: usize, frac: f32, file: String }

#[derive(serde::Serialize)]
struct Done { src: String, out: Option<String>, err: Option<String> }

#[tauri::command]
async fn convert(app: tauri::AppHandle, cancel: State<'_, Cancel>, files: Vec<String>, id: String, opts: Options) -> Result<Vec<Done>, String> {
    let flag = cancel.0.clone();
    flag.store(false, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || {
        let total = files.len();
        let mut res = Vec::new();
        for (i, p) in files.iter().enumerate() {
            if flag.load(Ordering::Relaxed) { break; }
            let (a, file) = (app.clone(), p.clone());
            let ctx = Ctx {
                progress: Arc::new(move |f| { let _ = a.emit("progress", Progress { index: i, total, frac: f, file: file.clone() }); }),
                cancel: flag.clone(),
            };
            let r = core::convert(&PathBuf::from(p), &id, &opts, &ctx);
            res.push(Done { src: p.clone(), out: r.as_ref().ok().map(|x| x.display().to_string()), err: r.err() });
        }
        res
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn cancel(c: State<'_, Cancel>) { c.0.store(true, Ordering::Relaxed) }

#[tauri::command]
fn engines() -> Vec<core::engines::Status> { core::engines::status() }

#[tauri::command]
async fn install_engine(app: tauri::AppHandle, cancel: State<'_, Cancel>, name: String) -> Result<(), String> {
    let flag = cancel.0.clone();
    flag.store(false, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || {
        let n2 = name.clone();
        let ctx = Ctx { progress: Arc::new(move |f| { let _ = app.emit("progress", Progress { index: 0, total: 1, frac: f, file: n2.clone() }); }), cancel: flag };
        core::engines::ensure(&name, &ctx).map(|_| ())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn thumbnail(path: String) -> Option<String> {
    use base64::Engine;
    core::thumbnail_png(&PathBuf::from(path), 160).map(|b| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
}

#[tauri::command]
fn reveal(path: String) { shell::reveal(&path) }

/// Windows'un arayüz dili Türkçe ise "tr", değilse "en".
#[tauri::command]
fn system_lang() -> String {
    #[cfg(windows)]
    {
        let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        if id & 0x3ff == 0x1f { return "tr".into(); }
        return "en".into();
    }
    #[cfg(not(windows))]
    { if std::env::var("LANG").unwrap_or_default().starts_with("tr") { "tr".into() } else { "en".into() } }
}

#[tauri::command]
fn open_url(url: String) { if url.starts_with("https://") { shell::open(&url) } }

/// Komut satırında ya da sağ tıkta verilen dosya yolları.
#[tauri::command]
fn initial_paths() -> Vec<String> {
    std::env::args().skip(1).filter(|a| !a.starts_with("--") && std::path::Path::new(a).exists()).collect()
}

#[tauri::command]
fn context_menu(enable: Option<bool>) -> Result<bool, String> { shell::context_menu(enable) }

/// GitHub'daki son sürümü kontrol eder; yeni sürüm varsa sürüm adını döndürür.
#[tauri::command]
async fn check_update() -> Option<(String, String)> {
    if REPO.starts_with("KULLANICI") { return None; }
    tauri::async_runtime::spawn_blocking(|| {
        let v: serde_json::Value = ureq::get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
            .set("User-Agent", "morph").call().ok()?.into_string().ok().and_then(|s| serde_json::from_str(&s).ok())?;
        let tag = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
        let num = |s: &str| s.split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
        let url = v["html_url"].as_str()?.to_string();
        (num(&tag) > num(env!("CARGO_PKG_VERSION"))).then_some((tag, url))
    }).await.ok().flatten()
}

fn main() {
    // Komut satırı modu: pencere açmadan dönüştür
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = shell::cli(&args) { std::process::exit(code); }
    shell::refresh_menu_if_moved();

    tauri::Builder::default()
        // Tek kopya: sağ tıkla birden çok dosya açılınca hepsi ilk pencerede toplanır
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            use tauri::{Emitter, Manager};
            let files: Vec<String> = argv.into_iter().skip(1).filter(|a| !a.starts_with("--") && std::path::Path::new(a).exists()).collect();
            if !files.is_empty() { let _ = app.emit("open-paths", files); }
            if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(Cancel::default())
        .invoke_handler(tauri::generate_handler![system_lang, recipes, set_lang, convert, cancel, engines, install_engine, thumbnail,
            reveal, open_url, initial_paths, context_menu, check_update])
        .run(tauri::generate_context!())
        .expect("Morph başlatılamadı");
}


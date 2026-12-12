//! Morph arayüzü — %100 Rust. WebAssembly'ye derlenir, Tauri penceresinde çalışır.
//! Görünüş `view.rs`'deki CSS ve sayfa yapısından gelir (eski arayüzle birebir aynı);
//! buradaki her davranış eski JavaScript'in satır satır Rust karşılığıdır.

mod view;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, HtmlElement, HtmlImageElement, HtmlInputElement};

// ---------------- Tauri köprüsü ----------------
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen)]
    async fn tauri_listen(event: &str, cb: &Closure<dyn FnMut(JsValue)>) -> JsValue;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "dialog"], js_name = open, catch)]
    async fn tauri_open(opts: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "app"], js_name = getVersion, catch)]
    async fn tauri_version() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "webview"], js_name = getCurrentWebview)]
    fn current_webview() -> JsValue;
}

fn has_tauri() -> bool { js_sys::Reflect::has(&window(), &"__TAURI__".into()).unwrap_or(false) }

async fn invoke(cmd: &str, args: Value) -> Result<Value, String> {
    let a = if args.is_null() { JsValue::UNDEFINED } else { to_js(&args) };
    match tauri_invoke(cmd, a).await {
        Ok(v) => Ok(serde_wasm_bindgen::from_value(v).unwrap_or(Value::Null)),
        Err(e) => Err(e.as_string().unwrap_or_else(|| format!("{e:?}"))),
    }
}
/// Tauri düz JS nesnesi ister (Map değil).
fn to_js(v: &Value) -> JsValue { v.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).unwrap_or(JsValue::NULL) }
fn fire(cmd: &'static str, args: Value) { spawn_local(async move { let _ = invoke(cmd, args).await; }); }

// ---------------- DOM yardımcıları ----------------
fn window() -> web_sys::Window { web_sys::window().unwrap() }
fn doc() -> web_sys::Document { window().document().unwrap() }
fn el(id: &str) -> HtmlElement { doc().get_element_by_id(id).unwrap().dyn_into().unwrap() }
fn input(id: &str) -> HtmlInputElement { el(id).dyn_into().unwrap() }
fn text(id: &str, s: &str) { el(id).set_text_content(Some(s)); }
fn style(e: &HtmlElement, k: &str, v: &str) { let _ = e.style().set_property(k, v); }
fn on(target: &web_sys::EventTarget, ev: &str, f: impl FnMut(web_sys::Event) + 'static) {
    let c = Closure::<dyn FnMut(web_sys::Event)>::new(f);
    let _ = target.add_event_listener_with_callback(ev, c.as_ref().unchecked_ref());
    c.forget();
}
fn click(id: &str, f: impl FnMut(web_sys::Event) + 'static) { on(&el(id), "click", f); }
fn body() -> HtmlElement { doc().body().unwrap() }
fn now() -> f64 { js_sys::Date::now() }
fn base_name(p: &str) -> String { p.rsplit(['\\', '/']).next().unwrap_or(p).to_string() }

// ---------------- localStorage ----------------
fn store_get<T: for<'a> Deserialize<'a>>(k: &str, d: T) -> T {
    window().local_storage().ok().flatten().and_then(|s| s.get_item(k).ok().flatten())
        .and_then(|v| serde_json::from_str(&v).ok()).unwrap_or(d)
}
fn store_set<T: Serialize>(k: &str, v: &T) {
    if let Some(s) = window().local_storage().ok().flatten() { let _ = s.set_item(k, &serde_json::to_string(v).unwrap_or_default()); }
}

// ---------------- durum ----------------
#[derive(Deserialize, Clone)]
struct Recipe { id: String, label: String }

#[derive(Default)]
struct State {
    lang: String,
    files: Vec<String>,
    recipes: Vec<Recipe>,
    busy: bool,
    last_out: Option<String>,
    last_recipe: String,
    link: Option<Box<dyn Fn()>>,
    pend: Vec<String>,
    timer: Option<i32>,
    last_load: f64,
    tauri: bool,
}
thread_local!(static S: RefCell<State> = RefCell::new(State::default()));
fn st<R>(f: impl FnOnce(&mut State) -> R) -> R { S.with(|s| f(&mut s.borrow_mut())) }

// ---------------- dil ----------------
fn t(k: &str) -> String {
    let en = st(|s| s.lang == "en");
    macro_rules! m { ($($k:literal => $tr:literal, $en:literal;)*) => { match k { $($k => if en { $en } else { $tr },)* _ => "" } } }
    m! {
        "file" => "Dosya", "File"; "folder" => "Klasör", "Folder"; "settings" => "Ayarlar", "Settings"; "engines" => "Motorlar", "Engines";
        "ctx" => "Sağ tık menüsü", "Context menu"; "about" => "Hakkında", "About"; "cancel" => "İptal", "Cancel";
        "reveal" => "Klasörde göster", "Show in folder"; "drop" => "Dosyaları buraya sürükle", "Drop files here";
        "dropHint" => "ya da tıklayıp seç — orijinaline dokunulmaz, yanına kopyası çıkar", "or click to choose — originals are never touched, a copy is saved next to them";
        "pick" => "Neye dönüştürmek istiyorsun?", "Convert to…"; "none" => "Bu dosya türü henüz desteklenmiyor", "This file type isn't supported yet";
        "common" => "Hepsine uygun dönüşümler:", "Conversions for all of them:"; "ready" => "Hazır", "Ready";
        "saved" => "✓ Kaydedildi: ", "✓ Saved: "; "cancelled" => "İptal edildi", "Cancelled"; "quality" => "Kalite", "Quality";
        "maxSize" => "En büyük kenar (px)", "Max edge (px)"; "targetMb" => "Video hedef boyut (MB)", "Video target size (MB)";
        "trim" => "Video kes (sn): başlangıç / bitiş", "Trim video (s): start / end"; "gif" => "GIF: fps / genişlik", "GIF: fps / width";
        "outDir" => "Kayıt yeri", "Save to"; "sameDir" => "Dosyanın yanı", "Next to file"; "setHint" => "Boş bırakılanlar kullanılmaz.", "Empty fields are ignored.";
        "reset" => "Sıfırla", "Reset"; "close" => "Kapat", "Close";
        "engHint" => "Bazı formatlar için ek motor gerekir. İndirilebilenler ilk kullanımda kendiliğinden iner.", "Some formats need an extra engine. Downloadable ones install automatically on first use.";
        "ok" => "Hazır ✓", "Ready ✓"; "get" => "İndir", "Download"; "install" => "Kur", "Install";
        "need" => "Bu dönüşüm için gerekli: ", "Required for this conversion: "; "report" => "Hatayı bildir", "Report bug";
        "on" => "Açık ✓", "On ✓"; "off" => "Kapalı", "Off";
        "ctxOn" => "Sağ tık menüsü eklendi — Windows 11: Shift + sağ tık", "Context menu added — Windows 11: Shift + right-click";
        "ctxOff" => "Sağ tık menüsü kaldırıldı", "Context menu removed";
        "aboutText" => "Morph 0.4 — %100 Rust, açık kaynak, çevrimdışı, reklamsız (MIT). Kısayollar: Ctrl+O dosya, Ctrl+Shift+O klasör, 1-9 format, Esc iptal, Ctrl+, ayarlar",
                       "Morph 0.4 — 100% Rust, open source, offline, no ads (MIT). Shortcuts: Ctrl+O file, Ctrl+Shift+O folder, 1-9 format, Esc cancel, Ctrl+, settings";
    }.to_string()
}
fn en() -> bool { st(|s| s.lang == "en") }
fn n_files(n: usize) -> String { if en() { format!("{n} files") } else { format!("{n} dosya") } }
fn working(l: &str) -> String { if en() { format!("Making {l}…") } else { format!("{l} hazırlanıyor…") } }
fn saved_n(a: usize, b: usize) -> String { if en() { format!("✓ Converted {a}/{b} files") } else { format!("✓ {a}/{b} dosya dönüştürüldü") } }
fn failed_n(n: usize) -> String { if en() { format!(" · {n} failed") } else { format!(" · {n} hata") } }
fn update_msg(v: &str) -> String { if en() { format!("New version available: {v} — click to download") } else { format!("Yeni sürüm var: {v} — indirmek için tıkla") } }

fn apply_lang() {
    let lang = st(|s| s.lang.clone());
    if let Some(h) = doc().document_element() { let _ = h.set_attribute("lang", &lang); }
    let nodes = doc().query_selector_all("[data-t]").unwrap();
    for i in 0..nodes.length() {
        if let Some(e) = nodes.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
            if let Some(k) = e.get_attribute("data-t") { e.set_text_content(Some(&t(&k))); }
        }
    }
    text("lang", if lang == "tr" { "EN" } else { "TR" });
    if st(|s| s.tauri) { fire("set_lang", json!({ "en": lang == "en" })); }
    let files = st(|s| s.files.clone());
    if files.is_empty() { text("fname", &t("drop")); text("hint", &t("dropHint")); } else { spawn_local(load(files)); }
    refresh_ctx(None); show_out(); status(&t("ready"), "", None, None);
}

// ---------------- tema ----------------
fn apply_theme() {
    let th: String = store_get("theme", "auto".into());
    let sys = window().match_media("(prefers-color-scheme: dark)").ok().flatten().map(|m| m.matches()).unwrap_or(false);
    let dark = th == "dark" || (th == "auto" && sys);
    let _ = body().class_list().toggle_with_force("dark", dark);
}

// ---------------- durum çubuğu ----------------
struct Link { label: String, go: Box<dyn Fn()> }
fn status(msg: &str, cls: &str, out: Option<String>, link: Option<Link>) {
    text("status", msg);
    el("statusBar").set_class_name(&format!("status {cls}"));
    style(&el("reveal"), "display", if out.is_some() { "inline-block" } else { "none" });
    style(&el("link"), "display", if link.is_some() { "inline-block" } else { "none" });
    if let Some(l) = &link { text("link", &l.label); }
    st(|s| { s.last_out = out; s.link = link.map(|l| l.go); });
}

// ---------------- dosyalar ----------------
async fn load(paths: Vec<String>) {
    st(|s| s.files = paths.clone());
    text("fname", &if paths.len() == 1 { base_name(&paths[0]) } else { n_files(paths.len()) });
    text("list", &if paths.len() > 1 { paths.iter().map(|p| base_name(p)).collect::<Vec<_>>().join(" · ") } else { String::new() });
    let recipes: Vec<Recipe> = if st(|s| s.tauri) {
        invoke("recipes", json!({ "files": paths })).await.ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
    } else {
        ["WEBP", "PNG", "JPG", "AVIF", "ICO", "PDF", "ZIP"].iter().map(|l| Recipe { id: l.to_string(), label: l.to_string() }).collect()
    };
    text("hint", &if recipes.is_empty() { t("none") } else if paths.len() > 1 { t("common") } else { t("pick") });
    // önizleme
    style(&el("thumb"), "display", "none");
    style(&el("logo"), "display", "");
    if st(|s| s.tauri) && paths.len() == 1 {
        let p = paths[0].clone();
        spawn_local(async move {
            if let Ok(Value::String(src)) = invoke("thumbnail", json!({ "path": p })).await {
                if st(|s| s.files.first() == Some(&p)) {
                    el("thumb").dyn_into::<HtmlImageElement>().unwrap().set_src(&src);
                    style(&el("thumb"), "display", "block");
                    style(&el("logo"), "display", "none");
                }
            }
        });
    }
    // en çok kullanılanlar öne
    let usage: Map<String, Value> = store_get("use", Map::new());
    let mut sorted = recipes.clone();
    sorted.sort_by_key(|r| std::cmp::Reverse(usage.get(&r.id).and_then(Value::as_u64).unwrap_or(0)));
    let f = el("formats");
    f.set_inner_html("");
    for (i, r) in sorted.iter().enumerate() {
        let b: HtmlElement = doc().create_element("button").unwrap().dyn_into().unwrap();
        let label: String = r.label.chars().filter(|c| !"<>&".contains(*c)).collect();
        b.set_inner_html(&format!("{}{label}", if i < 9 { format!("<sup>{}</sup>", i + 1) } else { String::new() }));
        let rr = r.clone();
        on(&b, "click", move |_| spawn_local(run(rr.clone())));
        let _ = f.append_child(&b);
    }
    st(|s| s.recipes = sorted);
    status(&t("ready"), "", None, None);
}

fn opts() -> Value {
    let s: Map<String, Value> = store_get("settings", Map::new());
    let num = |k: &str| -> Value {
        match s.get(k) {
            Some(Value::String(x)) if !x.is_empty() => x.parse::<f64>().map(Value::from).unwrap_or(Value::Null),
            Some(Value::Number(n)) => Value::Number(n.clone()),
            _ => Value::Null,
        }
    };
    let or = |v: Value, d: f64| if v.is_null() { Value::from(d) } else { v };
    json!({ "quality": or(num("quality"), 90.0), "max_size": num("max_size"), "target_mb": num("target_mb"), "trim_start": num("trim_start"),
            "trim_end": num("trim_end"), "gif_fps": or(num("gif_fps"), 12.0), "gif_width": or(num("gif_width"), 480.0),
            "out_dir": s.get("out_dir").cloned().unwrap_or(Value::Null) })
}

fn set_buttons(disabled: bool) {
    let c = el("formats").children();
    for i in 0..c.length() { if let Some(b) = c.item(i) { let _ = if disabled { b.set_attribute("disabled", "") } else { b.remove_attribute("disabled") }; } }
}
fn set_busy(on_: bool) { st(|s| s.busy = on_); let _ = body().class_list().toggle_with_force("busy", on_); }

async fn run(r: Recipe) {
    st(|s| s.last_recipe = r.id.clone());
    if st(|s| s.busy) { return; }
    if !st(|s| s.tauri) { return status("Demo", "", None, None); }
    set_busy(true);
    set_buttons(true);
    style(&el("fill"), "width", "0");
    status(&working(&r.label), "", None, None);
    let mut usage: Map<String, Value> = store_get("use", Map::new());
    let n = usage.get(&r.id).and_then(Value::as_u64).unwrap_or(0) + 1;
    usage.insert(r.id.clone(), n.into());
    store_set("use", &usage);
    let files = st(|s| s.files.clone());
    match invoke("convert", json!({ "files": files, "id": r.id, "opts": opts() })).await {
        Ok(Value::Array(res)) => {
            let ok: Vec<String> = res.iter().filter_map(|x| x["out"].as_str().map(String::from)).collect();
            let bad: Vec<String> = res.iter().filter_map(|x| x["err"].as_str().map(String::from)).collect();
            if !bad.is_empty() && ok.is_empty() { show_err(&bad[0]); }
            else if res.len() < files.len() && bad.is_empty() { status(&t("cancelled"), "", None, None); }
            else if files.len() == 1 { status(&format!("{}{}", t("saved"), ok[0]), "ok", Some(ok[0].clone()), None); }
            else {
                let extra = if bad.is_empty() { String::new() } else { format!("{}: {}", failed_n(bad.len()), bad[0]) };
                status(&format!("{}{extra}", saved_n(ok.len(), files.len())), if bad.is_empty() { "ok" } else { "err" }, ok.first().cloned(), None);
            }
        }
        Ok(_) => {}
        Err(e) => show_err(&e),
    }
    set_busy(false);
    set_buttons(false);
}

async fn report(err: String) {
    // dosyanın adı/yolu gönderilmez, sadece uzantısı
    let (files, recipe) = st(|s| (s.files.clone(), s.last_recipe.clone()));
    let name = base_name(files.first().map(String::as_str).unwrap_or(""));
    let ext = name.split('.').skip(1).last().unwrap_or("?").to_string();
    let ver = tauri_version().await.ok().and_then(|v| v.as_string()).unwrap_or_else(|| "?".into());
    let ua = window().navigator().user_agent().unwrap_or_default();
    let win = ua.split("Windows NT ").nth(1).map(|x| format!("Windows NT {}", x.split([';', ')']).next().unwrap_or(""))).unwrap_or_else(|| "?".into());
    let body_ = format!("**Morph:** {ver}\n**Dönüşüm / Conversion:** {recipe}\n**Dosya türü / File type:** .{ext}\n**Windows:** {win}\n\n**Hata / Error:**\n```\n{err}\n```\n\n(İstersen ne yaptığını kısaca yaz / Optionally describe what you did)");
    let title: String = err.lines().next().unwrap_or("").chars().take(80).collect();
    let enc = |s: &str| String::from(js_sys::encode_uri_component(s));
    let url = format!("https://github.com/mert03032014-ops/morph-converter/issues/new?labels=bug&title={}&body={}",
                      enc(&format!("[{recipe}] .{ext}: {title}")), enc(&body_));
    let _ = invoke("open_url", json!({ "url": url })).await;
}

fn show_err(e: &str) {
    if let Some(rest) = e.strip_prefix("NEED:") {
        let (title, url) = rest.split_once('|').unwrap_or((rest, ""));
        let url = url.to_string();
        return status(&format!("{}{title}", t("need")), "err", None,
            Some(Link { label: t("install"), go: Box::new(move || fire("open_url", json!({ "url": url }))) }));
    }
    let link = if st(|s| s.tauri) && e != t("cancelled") {
        let er = e.to_string();
        Some(Link { label: t("report"), go: Box::new(move || spawn_local(report(er.clone()))) })
    } else { None };
    status(&format!("✗ {e}"), "err", None, link);
}

// ---------------- seçme ----------------
async fn pick(directory: bool) {
    if !st(|s| s.tauri) || st(|s| s.busy) { return; }
    let o = to_js(&json!({ "directory": directory, "multiple": true }));
    if let Ok(v) = tauri_open(o).await {
        let v: Value = serde_wasm_bindgen::from_value(v).unwrap_or(Value::Null);
        let list: Vec<String> = match v { Value::Array(a) => a.into_iter().filter_map(|x| x.as_str().map(String::from)).collect(),
                                          Value::String(s) => vec![s], _ => vec![] };
        if !list.is_empty() { load(list).await; }
    }
}

// ---------------- ayarlar ----------------
const FIELDS: [&str; 7] = ["quality", "max_size", "target_mb", "trim_start", "trim_end", "gif_fps", "gif_width"];
fn fill_settings() {
    let mut s: Map<String, Value> = json!({ "quality": 90, "gif_fps": 12, "gif_width": 480 }).as_object().unwrap().clone();
    for (k, v) in store_get::<Map<String, Value>>("settings", Map::new()) { s.insert(k, v); }
    for k in FIELDS {
        let v = match s.get(k) { Some(Value::String(x)) => x.clone(), Some(Value::Number(n)) => n.to_string(), _ => String::new() };
        input(k).set_value(&v);
    }
    text("qv", &input("quality").value());
    show_out();
}
fn save_settings() {
    let mut s: Map<String, Value> = store_get("settings", Map::new());
    for k in FIELDS { s.insert(k.into(), input(k).value().into()); }
    store_set("settings", &s);
    text("qv", &input("quality").value());
}
fn show_out() {
    let s: Map<String, Value> = store_get("settings", Map::new());
    text("outPick", &match s.get("out_dir").and_then(Value::as_str) { Some(d) => base_name(d), None => t("sameDir") });
}

// ---------------- motorlar ----------------
#[derive(Deserialize)]
struct Engine { name: String, title: String, ready: bool, auto: bool, link: Option<String> }
async fn show_engines() {
    let list: Vec<Engine> = if st(|s| s.tauri) { invoke("engines", Value::Null).await.ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default() } else { vec![] };
    let box_ = el("engList");
    box_.set_inner_html("");
    for e in list {
        let row = doc().create_element("div").unwrap();
        row.set_class_name("eng");
        let span = doc().create_element("span").unwrap();
        span.set_text_content(Some(&e.title));
        let _ = row.append_child(&span);
        let b: HtmlElement = doc().create_element("button").unwrap().dyn_into().unwrap();
        b.set_class_name("act");
        if e.ready { b.set_text_content(Some(&t("ok"))); let _ = b.set_attribute("disabled", ""); }
        else if e.auto {
            b.set_text_content(Some(&t("get")));
            let (name, title, bb) = (e.name.clone(), e.title.clone(), b.clone());
            on(&b, "click", move |_| {
                let (name, title) = (name.clone(), title.clone());
                let _ = bb.set_attribute("disabled", "");
                let _ = el("engPanel").class_list().remove_1("open");
                set_busy(true);
                spawn_local(async move {
                    match invoke("install_engine", json!({ "name": name })).await {
                        Ok(_) => status(&format!("{title} ✓"), "ok", None, None),
                        Err(x) => show_err(&x),
                    }
                    set_busy(false);
                });
            });
        } else {
            b.set_text_content(Some(&t("install")));
            let link = e.link.clone().unwrap_or_default();
            on(&b, "click", move |_| fire("open_url", json!({ "url": link })));
        }
        let _ = row.append_child(&b);
        let _ = box_.append_child(&row);
    }
    let _ = el("engPanel").class_list().add_1("open");
}

// ---------------- sağ tık menüsü ----------------
fn refresh_ctx(enable: Option<bool>) {
    if !st(|s| s.tauri) { return; }
    spawn_local(async move {
        match invoke("context_menu", json!({ "enable": enable })).await {
            Ok(v) => {
                let on_ = v.as_bool().unwrap_or(false);
                text("ctx", &format!("{}: {}", t("ctx"), if on_ { t("on") } else { t("off") }));
                let _ = el("ctx").set_attribute("data-on", if on_ { "1" } else { "" });
                if enable.is_some() { status(&if on_ { t("ctxOn") } else { t("ctxOff") }, "ok", None, None); }
            }
            Err(_) => style(&el("ctx"), "display", "none"),
        }
    });
}

fn close_panels() {
    let p = doc().query_selector_all(".panel").unwrap();
    for i in 0..p.length() { if let Some(e) = p.item(i).and_then(|n| n.dyn_into::<Element>().ok()) { let _ = e.class_list().remove_1("open"); } }
}

// ---------------- başlangıç ----------------
#[wasm_bindgen(start)]
pub fn start() {
    // görünüş: eski sayfanın CSS'i ve yapısı aynen
    let css = doc().create_element("style").unwrap();
    css.set_text_content(Some(view::CSS));
    let _ = doc().head().unwrap().append_child(&css);
    doc().set_title("Morph");
    body().set_inner_html(view::BODY);

    let tauri = has_tauri();
    let lang: Option<String> = store_get("lang3", None);
    st(|s| { s.tauri = tauri; s.lang = lang.clone().unwrap_or_else(|| "en".into()); });

    // olaylar
    click("lang", |_| {
        st(|s| s.lang = if s.lang == "tr" { "en".into() } else { "tr".into() });
        store_set("lang3", &st(|s| s.lang.clone()));
        apply_lang();
    });
    click("theme", |_| {
        let dark = body().class_list().contains("dark");
        store_set("theme", &if dark { "light" } else { "dark" });
        apply_theme();
    });
    apply_theme();
    click("reveal", |_| { if let Some(p) = st(|s| s.last_out.clone()) { fire("reveal", json!({ "path": p })); } });
    click("link", |_| S.with(|s| if let Some(go) = &s.borrow().link { go() }));
    click("stop", |_| fire("cancel", Value::Null));
    click("drop", |_| spawn_local(pick(false)));
    click("openFile", |_| spawn_local(pick(false)));
    click("openDir", |_| spawn_local(pick(true)));
    click("about", |_| status(&t("aboutText"), "", None, None));
    for k in FIELDS { on(&el(k), "input", |_| save_settings()); }
    click("outPick", |_| spawn_local(async {
        let mut s: Map<String, Value> = store_get("settings", Map::new());
        if s.get("out_dir").map(|v| !v.is_null()).unwrap_or(false) { s.insert("out_dir".into(), Value::Null); }
        else if st(|s| s.tauri) {
            let o = to_js(&json!({ "directory": true }));
            let d = tauri_open(o).await.ok().and_then(|v| v.as_string());
            s.insert("out_dir".into(), d.map(Value::from).unwrap_or(Value::Null));
        }
        store_set("settings", &s);
        show_out();
    }));
    click("setReset", |_| { store_set("settings", &Map::new()); fill_settings(); });
    click("setBtn", |_| { fill_settings(); let _ = el("setPanel").class_list().add_1("open"); });
    click("setClose", |_| { let _ = el("setPanel").class_list().remove_1("open"); });
    click("engBtn", |_| spawn_local(show_engines()));
    click("engClose", |_| { let _ = el("engPanel").class_list().remove_1("open"); });
    click("ctx", |_| { let on_ = el("ctx").get_attribute("data-on").unwrap_or_default() == "1"; refresh_ctx(Some(!on_)); });

    // kısayollar
    on(&doc(), "keydown", |e| {
        let e: web_sys::KeyboardEvent = e.dyn_into().unwrap();
        let key = e.key();
        if key == "Escape" { if st(|s| s.busy && s.tauri) { fire("cancel", Value::Null); } close_panels(); }
        if e.ctrl_key() && key.to_lowercase() == "o" { e.prevent_default(); spawn_local(pick(e.shift_key())); }
        if e.ctrl_key() && key == "," { e.prevent_default(); el("setBtn").click(); }
        let panel_open = doc().query_selector(".panel.open").ok().flatten().is_some();
        let in_input = doc().active_element().map(|a| a.tag_name() == "INPUT").unwrap_or(false);
        if !e.ctrl_key() && key.len() == 1 && ('1'..='9').contains(&key.chars().next().unwrap()) && !panel_open && !in_input {
            let i: u32 = key.parse::<u32>().unwrap() - 1;
            if let Some(b) = el("formats").children().item(i) { if let Ok(b) = b.dyn_into::<HtmlElement>() { b.click(); } }
        }
    });

    apply_lang();

    if tauri {
        // ilerleme
        let prog = Closure::<dyn FnMut(JsValue)>::new(|ev: JsValue| {
            let p: Value = serde_wasm_bindgen::from_value(js_sys::Reflect::get(&ev, &"payload".into()).unwrap_or(JsValue::NULL)).unwrap_or(Value::Null);
            let (i, n, f) = (p["index"].as_f64().unwrap_or(0.0), p["total"].as_f64().unwrap_or(1.0), p["frac"].as_f64().unwrap_or(0.0));
            style(&el("fill"), "width", &format!("{:.1}%", (i + f) / n * 100.0));
            text("pct", &format!("{}{}%", if n > 1.0 { format!("{}/{} · ", i as u32 + 1, n as u32) } else { String::new() }, (f * 100.0).round()));
        });
        // sürükle-bırak
        let dd = Closure::<dyn FnMut(JsValue)>::new(|ev: JsValue| {
            let p: Value = serde_wasm_bindgen::from_value(js_sys::Reflect::get(&ev, &"payload".into()).unwrap_or(JsValue::NULL)).unwrap_or(Value::Null);
            let ty = p["type"].as_str().unwrap_or("");
            let _ = el("drop").class_list().toggle_with_force("over", ty == "over" || ty == "enter");
            let paths: Vec<String> = p["paths"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            if ty == "drop" && !paths.is_empty() && !st(|s| s.busy) { spawn_local(load(paths)); }
        });
        let wv = current_webview();
        if let Ok(f) = js_sys::Reflect::get(&wv, &"onDragDropEvent".into()).and_then(|f| f.dyn_into::<js_sys::Function>()) {
            let _ = f.call1(&wv, dd.as_ref());
        }
        dd.forget();
        // sağ tıkla birden çok dosya: diğer kopyalar dosyalarını buraya yollar, kısa sürede gelenler birleştirilir
        let paths_cb = Closure::<dyn FnMut(JsValue)>::new(|ev: JsValue| {
            if st(|s| s.busy) { return; }
            let p: Vec<String> = serde_wasm_bindgen::from_value(js_sys::Reflect::get(&ev, &"payload".into()).unwrap_or(JsValue::NULL)).unwrap_or_default();
            if let Some(old) = st(|s| { s.pend.extend(p); s.timer.take() }) { window().clear_timeout_with_handle(old); }
            let later = Closure::once_into_js(|| {
                let all = st(|s| {
                    let mut all = if now() - s.last_load < 3000.0 { s.files.clone() } else { vec![] };
                    for x in s.pend.drain(..) { if !all.contains(&x) { all.push(x); } }
                    s.last_load = now();
                    all
                });
                spawn_local(load(all));
            });
            let h = window().set_timeout_with_callback_and_timeout_and_arguments_0(later.unchecked_ref(), 400).unwrap_or(0);
            st(|s| s.timer = Some(h));
        });
        spawn_local(async move {
            tauri_listen("progress", &prog).await;
            prog.forget();
            tauri_listen("open-paths", &paths_cb).await;
            paths_cb.forget();
        });
        if !store_get("menu-v3", false) { store_set("menu-v3", &true); refresh_ctx(Some(true)); }
        spawn_local(async move {
            if lang.is_none() {
                if let Ok(Value::String(l)) = invoke("system_lang", Value::Null).await { st(|s| s.lang = l); apply_lang(); }
            }
            if let Ok(Value::Array(p)) = invoke("initial_paths", Value::Null).await {
                let p: Vec<String> = p.into_iter().filter_map(|x| x.as_str().map(String::from)).collect();
                if !p.is_empty() { st(|s| s.last_load = now()); load(p).await; }
            }
            if let Ok(Value::Array(v)) = invoke("check_update", Value::Null).await {
                if let (Some(ver), Some(url)) = (v.first().and_then(Value::as_str), v.get(1).and_then(Value::as_str)) {
                    let u = el("update");
                    u.set_text_content(Some(&update_msg(ver)));
                    style(&u, "display", "block");
                    let url = url.to_string();
                    on(&u, "click", move |_| fire("open_url", json!({ "url": url })));
                }
            }
        });
    } else if window().location().hash().unwrap_or_default().starts_with("#demo") {
        // tarayıcıda arayüzü göstermek için örnek görünüm
        if window().location().hash().unwrap_or_default() == "#demo-dark" { let _ = body().class_list().add_1("dark"); }
        spawn_local(async {
            load(vec![r"C:\Users\Mert\Desktop\tatil-1.heic".into(), r"C:\Users\Mert\Desktop\tatil-2.heic".into(), r"C:\Users\Mert\Desktop\tatil-3.heic".into()]).await;
            let _ = body().class_list().add_1("busy");
            style(&el("fill"), "width", "58%");
            text("pct", "2/3 · 74%");
            status(&working("WEBP"), "", None, None);
        });
    }
}

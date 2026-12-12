// Windows'ta arkada konsol penceresi açılmasın
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod install;
mod shell;

use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use morph_core::{self as core, Ctx, Options, Recipe};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

pub const REPO: &str = "mert03032014-ops/morph-converter";
const ORANGE: Color32 = Color32::from_rgb(240, 140, 0);

// ---------------- dil ----------------
fn tr(en: bool, key: &str) -> &'static str {
    macro_rules! m { ($($k:literal => $t:literal, $e:literal;)*) => { match key { $($k => if en { $e } else { $t },)* _ => "?" } } }
    m! {
        "file" => "Dosya", "File"; "folder" => "Klasör", "Folder"; "settings" => "Ayarlar", "Settings";
        "engines" => "Motorlar", "Engines"; "ctx" => "Sağ tık", "Context menu"; "install" => "Kur", "Install";
        "about" => "Hakkında", "About"; "drop" => "Dosyaları buraya sürükle", "Drop files here";
        "drop2" => "ya da tıklayıp seç — orijinaline dokunulmaz, yanına kopyası çıkar", "or click to choose — originals stay untouched, a copy is saved next to them";
        "pick" => "Neye dönüştürmek istiyorsun?", "Convert to…"; "common" => "Hepsine uygun dönüşümler:", "Conversions for all of them:";
        "none" => "Bu dosya türü henüz desteklenmiyor", "This file type isn't supported yet";
        "ready" => "Hazır", "Ready"; "cancel" => "İptal", "Cancel"; "reveal" => "Klasörde göster", "Show in folder";
        "saved" => "✓ Kaydedildi: ", "✓ Saved: "; "cancelled" => "İptal edildi", "Cancelled";
        "quality" => "Kalite", "Quality"; "maxsize" => "En büyük kenar (px)", "Max edge (px)";
        "target" => "Video hedef boyut (MB)", "Video target size (MB)"; "trim" => "Video kes (sn)", "Trim video (s)";
        "gif" => "GIF fps / genişlik", "GIF fps / width"; "out" => "Kayıt yeri", "Save to"; "same" => "Dosyanın yanı", "Next to file";
        "choose" => "Seç", "Choose"; "reset" => "Sıfırla", "Reset"; "empty" => "boş = kullanılmaz", "empty = off";
        "ok" => "Hazır ✓", "Ready ✓"; "get" => "İndir", "Download"; "setup" => "Kur", "Install";
        "enghint" => "Bazı formatlar ek motor ister. İndirilebilenler ilk kullanımda kendiliğinden iner.", "Some formats need an extra engine. Downloadable ones install automatically on first use.";
        "need" => "Bu dönüşüm için gerekli: ", "Required for this conversion: ";
        "on" => "Açık ✓", "On ✓"; "off" => "Kapalı", "Off"; "update" => "Yeni sürüm var: ", "New version: ";
        "installed" => "Morph kuruldu: Başlat menüsünde ve sağ tık menüsünde.", "Morph installed: Start menu and context menu.";
        "aboutt" => "Morph 0.4 — %100 Rust, açık kaynak, çevrimdışı, reklamsız (MIT). Kısayollar: Ctrl+O dosya, 1-9 format, Esc iptal", "Morph 0.4 — 100% Rust, open source, offline, ad-free (MIT). Shortcuts: Ctrl+O file, 1-9 format, Esc cancel";
    }
}

// ---------------- kalıcı ayarlar ----------------
#[derive(serde::Serialize, serde::Deserialize, Clone)]
#[serde(default)]
struct Prefs {
    en: bool, dark: bool, quality: u8, max_size: String, target_mb: String, trim_start: String, trim_end: String,
    gif_fps: u32, gif_width: u32, out_dir: Option<PathBuf>, usage: HashMap<String, u32>, first_run_done: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self { en: false, dark: true, quality: 90, max_size: String::new(), target_mb: String::new(), trim_start: String::new(),
               trim_end: String::new(), gif_fps: 12, gif_width: 480, out_dir: None, usage: HashMap::new(), first_run_done: false }
    }
}
impl Prefs {
    fn options(&self) -> Options {
        let num = |s: &str| s.trim().replace(',', ".").parse::<f64>().ok();
        Options { quality: self.quality, max_size: num(&self.max_size).map(|x| x as u32), target_mb: num(&self.target_mb).map(|x| x as f32),
                  trim_start: num(&self.trim_start), trim_end: num(&self.trim_end), gif_fps: self.gif_fps, gif_width: self.gif_width,
                  out_dir: self.out_dir.clone() }
    }
}

enum Msg { Progress { index: usize, total: usize, frac: f32 }, Done(Vec<(String, Result<PathBuf, String>)>), Engine(Result<(), String>), Update(String, String) }

#[derive(PartialEq)]
enum Status { Plain, Ok, Err }

struct App {
    p: Prefs,
    files: Vec<PathBuf>,
    recipes: Vec<Recipe>,
    thumb: Option<egui::TextureHandle>,
    busy: bool,
    progress: (usize, usize, f32),
    cancel: Arc<AtomicBool>,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    status: (String, Status),
    last_out: Option<PathBuf>,
    need_link: Option<String>,
    show_settings: bool,
    show_engines: bool,
    ctx_on: Option<bool>,
    update: Option<(String, String)>,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let p: Prefs = cc.storage.and_then(|s| eframe::get_value(s, "prefs")).unwrap_or_default();
        core::set_english(p.en);
        let (tx, rx) = mpsc::channel();
        // güncelleme kontrolü
        let (t2, c2) = (tx.clone(), cc.egui_ctx.clone());
        std::thread::spawn(move || {
            let v: Option<serde_json::Value> = ureq::get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
                .set("User-Agent", "morph").call().ok().and_then(|r| r.into_string().ok()).and_then(|s| serde_json::from_str(&s).ok());
            if let Some(v) = v {
                let tag = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
                let num = |s: &str| s.split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
                if num(&tag) > num(env!("CARGO_PKG_VERSION")) {
                    let _ = t2.send(Msg::Update(tag, v["html_url"].as_str().unwrap_or("").into()));
                    c2.request_repaint();
                }
            }
        });
        let mut app = Self { p, files: vec![], recipes: vec![], thumb: None, busy: false, progress: (0, 1, 0.0),
            cancel: Arc::new(AtomicBool::new(false)), tx, rx, status: (String::new(), Status::Plain), last_out: None,
            need_link: None, show_settings: false, show_engines: false, ctx_on: shell::context_menu(None).ok(), update: None };
        // ilk açılışta sağ tık menüsünü ekle
        if !app.p.first_run_done {
            app.p.first_run_done = true;
            app.ctx_on = shell::context_menu(Some(true)).ok();
        }
        let start: Vec<PathBuf> = std::env::args().skip(1).filter(|a| !a.starts_with("--")).map(PathBuf::from).filter(|p| p.exists()).collect();
        if !start.is_empty() { app.load(&cc.egui_ctx, start); }
        app.set_status(app.t("ready").into(), Status::Plain);
        app
    }

    fn t(&self, k: &str) -> &'static str { tr(self.p.en, k) }
    fn set_status(&mut self, s: String, k: Status) { self.status = (s, k); self.need_link = None; }

    fn load(&mut self, ctx: &egui::Context, files: Vec<PathBuf>) {
        self.recipes = core::common_recipes(&files);
        let use_ = &self.p.usage;
        self.recipes.sort_by_key(|r| std::cmp::Reverse(*use_.get(&r.id).unwrap_or(&0)));
        self.thumb = None;
        if files.len() == 1 {
            if let Some(png) = core::thumbnail_png(&files[0], 220) {
                if let Ok(img) = image::load_from_memory(&png) {
                    let rgba = img.to_rgba8();
                    let ci = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba);
                    self.thumb = Some(ctx.load_texture("thumb", ci, Default::default()));
                }
            }
        }
        self.files = files;
        self.last_out = None;
        self.set_status(self.t("ready").into(), Status::Plain);
    }

    fn run(&mut self, ctx: &egui::Context, r: Recipe) {
        if self.busy || self.files.is_empty() { return; }
        *self.p.usage.entry(r.id.clone()).or_default() += 1;
        self.busy = true;
        self.progress = (0, self.files.len(), 0.0);
        self.cancel.store(false, Ordering::Relaxed);
        self.set_status(format!("{} …", r.label), Status::Plain);
        let (files, opts, tx, cancel, c) = (self.files.clone(), self.p.options(), self.tx.clone(), self.cancel.clone(), ctx.clone());
        std::thread::spawn(move || {
            let total = files.len();
            let mut res = Vec::new();
            for (i, f) in files.iter().enumerate() {
                if cancel.load(Ordering::Relaxed) { break; }
                let (t2, c2) = (tx.clone(), c.clone());
                let cx = Ctx { progress: Arc::new(move |frac| { let _ = t2.send(Msg::Progress { index: i, total, frac }); c2.request_repaint(); }), cancel: cancel.clone() };
                res.push((f.display().to_string(), core::convert(f, &r.id, &opts, &cx)));
            }
            let _ = tx.send(Msg::Done(res));
            c.request_repaint();
        });
    }

    fn show_error(&mut self, e: &str) {
        if let Some(rest) = e.strip_prefix("NEED:") {
            let (title, url) = rest.split_once('|').unwrap_or((rest, ""));
            self.set_status(format!("{}{}", self.t("need"), title), Status::Err);
            self.need_link = Some(url.to_string());
        } else {
            self.set_status(format!("✗ {e}"), Status::Err);
        }
    }

    fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Progress { index, total, frac } => self.progress = (index, total, frac),
                Msg::Update(v, u) => self.update = Some((v, u)),
                Msg::Engine(r) => { self.busy = false; match r { Ok(_) => self.set_status("✓".into(), Status::Ok), Err(e) => self.show_error(&e) } }
                Msg::Done(res) => {
                    self.busy = false;
                    let ok: Vec<_> = res.iter().filter_map(|(_, r)| r.as_ref().ok().cloned()).collect();
                    let bad: Vec<_> = res.iter().filter_map(|(_, r)| r.as_ref().err().cloned()).collect();
                    if ok.is_empty() && !bad.is_empty() { self.show_error(&bad[0]); }
                    else if res.len() < self.files.len() && bad.is_empty() { self.set_status(self.t("cancelled").into(), Status::Plain); }
                    else if self.files.len() == 1 { self.set_status(format!("{}{}", self.t("saved"), ok[0].display()), Status::Ok); }
                    else {
                        let s = if self.p.en { format!("✓ {}/{} files converted", ok.len(), self.files.len()) } else { format!("✓ {}/{} dosya dönüştürüldü", ok.len(), self.files.len()) };
                        let s = if bad.is_empty() { s } else { format!("{s} · ✗ {}", bad[0]) };
                        self.set_status(s, if bad.is_empty() { Status::Ok } else { Status::Err });
                    }
                    self.last_out = ok.first().cloned();
                }
            }
        }
    }

    fn pick(&mut self, ctx: &egui::Context, folder: bool) {
        if self.busy { return; }
        let d = rfd::FileDialog::new();
        let picked = if folder { d.pick_folders() } else { d.pick_files() };
        if let Some(f) = picked.filter(|f| !f.is_empty()) { self.load(ctx, f); }
    }
}

/// Turuncu "⇄" logosu, tamamen çizimle.
fn logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, size * 0.2, ORANGE);
    let s = size / 512.0;
    let at = |x: f32, y: f32| rect.min + Vec2::new(x * s, y * s);
    p.rect_filled(egui::Rect::from_min_max(at(110.0, 170.0), at(370.0, 210.0)), 0.0, Color32::WHITE);
    p.add(egui::Shape::convex_polygon(vec![at(360.0, 130.0), at(430.0, 190.0), at(360.0, 250.0)], Color32::WHITE, Stroke::NONE));
    p.rect_filled(egui::Rect::from_min_max(at(142.0, 302.0), at(402.0, 342.0)), 0.0, Color32::WHITE);
    p.add(egui::Shape::convex_polygon(vec![at(152.0, 262.0), at(82.0, 322.0), at(152.0, 382.0)], Color32::WHITE, Stroke::NONE));
}

impl eframe::App for App {
    fn save(&mut self, s: &mut dyn eframe::Storage) { eframe::set_value(s, "prefs", &self.p); }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll();
        ctx.set_visuals(if self.p.dark { egui::Visuals::dark() } else { egui::Visuals::light() });

        // sürükle-bırak
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() && !self.busy { self.load(ctx, dropped); }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());

        // kısayollar
        let (ctrl_o, esc, num) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::O), i.key_pressed(egui::Key::Escape),
            [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5, egui::Key::Num6, egui::Key::Num7, egui::Key::Num8, egui::Key::Num9]
                .iter().position(|k| i.key_pressed(*k))));
        if ctrl_o { self.pick(ctx, false); }
        if esc { self.cancel.store(true, Ordering::Relaxed); self.show_settings = false; self.show_engines = false; }
        if let Some(n) = num { if !self.show_settings { if let Some(r) = self.recipes.get(n).cloned() { self.run(ctx, r); } } }

        // ---- menü ----
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(self.t("file")).clicked() { self.pick(ctx, false); }
                if ui.button(self.t("folder")).clicked() { self.pick(ctx, true); }
                if ui.button(self.t("settings")).clicked() { self.show_settings = !self.show_settings; }
                if ui.button(self.t("engines")).clicked() { self.show_engines = !self.show_engines; }
                if let Some(on) = self.ctx_on {
                    let label = format!("{}: {}", self.t("ctx"), if on { self.t("on") } else { self.t("off") });
                    if ui.button(label).clicked() { self.ctx_on = shell::context_menu(Some(!on)).ok(); }
                }
                if cfg!(windows) && !install::is_installed() && ui.button(self.t("install")).clicked() {
                    match install::install() {
                        Ok(_) => { let _ = shell::context_menu(Some(true)); self.ctx_on = Some(true); self.set_status(self.t("installed").into(), Status::Ok); }
                        Err(e) => self.show_error(&e),
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(self.t("about")).clicked() { self.set_status(self.t("aboutt").into(), Status::Plain); }
                    if ui.button(if self.p.en { "TR" } else { "EN" }).clicked() {
                        self.p.en = !self.p.en; core::set_english(self.p.en);
                        if !self.files.is_empty() { let f = self.files.clone(); self.load(ctx, f); } else { self.set_status(self.t("ready").into(), Status::Plain); }
                    }
                    if ui.button(if self.p.dark { "☀" } else { "🌙" }).clicked() { self.p.dark = !self.p.dark; }
                });
            });
        });
        if let Some((v, url)) = self.update.clone() {
            egui::TopBottomPanel::top("update").frame(egui::Frame::none().fill(ORANGE).inner_margin(6.0)).show(ctx, |ui| {
                if ui.add(egui::Label::new(RichText::new(format!("{}{v}", self.t("update"))).color(Color32::WHITE)).sense(egui::Sense::click())).clicked() { shell::open(&url); }
            });
        }

        // ---- durum çubuğu ----
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let col = match self.status.1 { Status::Ok => Color32::from_rgb(80, 190, 100), Status::Err => Color32::from_rgb(235, 100, 90), Status::Plain => ui.visuals().weak_text_color() };
                if let Some(out) = self.last_out.clone() {
                    if ui.small_button(self.t("reveal")).clicked() { shell::reveal(&out.display().to_string()); }
                }
                if let Some(url) = self.need_link.clone() {
                    if ui.small_button(self.t("setup")).clicked() { shell::open(&url); }
                }
                ui.add(egui::Label::new(RichText::new(&self.status.0).color(col)).truncate());
            });
        });

        // ---- ana alan ----
        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_size();
            let drop_h = (avail.y - 150.0).max(180.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail.x, drop_h), egui::Sense::click());
            let border = if hovering { ORANGE } else { ui.visuals().widgets.noninteractive.bg_stroke.color };
            ui.painter().rect(rect, 10.0, ui.visuals().extreme_bg_color, Stroke::new(2.0_f32, border));
            if resp.clicked() { self.pick(ctx, false); }
            let mut child = ui.child_ui(rect.shrink(16.0), egui::Layout::top_down(egui::Align::Center), None);
            child.add_space(((rect.height() - 230.0) / 2.0).max(4.0));
            if let Some(t) = &self.thumb { child.add(egui::Image::new(t).max_height(120.0).rounding(6.0)); } else { logo(&mut child, 84.0); }
            child.add_space(8.0);
            let name = match self.files.len() {
                0 => self.t("drop").to_string(),
                1 => self.files[0].file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                n => if self.p.en { format!("{n} files") } else { format!("{n} dosya") },
            };
            child.label(RichText::new(name).size(18.0).strong());
            let hint = if self.files.is_empty() { self.t("drop2") } else if self.recipes.is_empty() { self.t("none") }
                       else if self.files.len() > 1 { self.t("common") } else { self.t("pick") };
            child.label(RichText::new(hint).weak());

            ui.add_space(10.0);
            // format butonları
            let recipes = self.recipes.clone();
            egui::ScrollArea::vertical().max_height(90.0).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for (i, r) in recipes.iter().enumerate() {
                        let txt = if i < 9 { format!("{}  {}", i + 1, r.label) } else { r.label.clone() };
                        let b = egui::Button::new(RichText::new(txt).size(15.0)).min_size(Vec2::new(80.0, 32.0));
                        if ui.add_enabled(!self.busy, b).clicked() { self.run(ctx, r.clone()); }
                    }
                });
            });
            if self.busy {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let (i, n, f) = self.progress;
                    let all = (i as f32 + f) / n.max(1) as f32;
                    let txt = if n > 1 { format!("{}/{} · {:.0}%", i + 1, n, f * 100.0) } else { format!("{:.0}%", f * 100.0) };
                    if ui.button(self.t("cancel")).clicked() { self.cancel.store(true, Ordering::Relaxed); }
                    ui.add(egui::ProgressBar::new(all).text(txt).fill(ORANGE));
                });
            }
        });

        // ---- ayarlar ----
        let mut open = self.show_settings;
        egui::Window::new(self.t("settings")).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            let en = self.p.en;
            egui::Grid::new("set").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
                ui.label(tr(en, "quality")); ui.add(egui::Slider::new(&mut self.p.quality, 1..=100)); ui.end_row();
                ui.label(tr(en, "maxsize")); ui.add(egui::TextEdit::singleline(&mut self.p.max_size).hint_text(tr(en, "empty")).desired_width(120.0)); ui.end_row();
                ui.label(tr(en, "target")); ui.add(egui::TextEdit::singleline(&mut self.p.target_mb).hint_text(tr(en, "empty")).desired_width(120.0)); ui.end_row();
                ui.label(tr(en, "trim")); ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.p.trim_start).hint_text("0").desired_width(56.0));
                    ui.add(egui::TextEdit::singleline(&mut self.p.trim_end).hint_text("∞").desired_width(56.0));
                }); ui.end_row();
                ui.label(tr(en, "gif")); ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut self.p.gif_fps).range(1..=60));
                    ui.add(egui::DragValue::new(&mut self.p.gif_width).range(16..=4000));
                }); ui.end_row();
                ui.label(tr(en, "out")); ui.horizontal(|ui| {
                    let cur = self.p.out_dir.as_ref().and_then(|d| d.file_name()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| tr(en, "same").into());
                    ui.label(cur);
                    if ui.small_button(tr(en, "choose")).clicked() { if let Some(d) = rfd::FileDialog::new().pick_folder() { self.p.out_dir = Some(d); } }
                    if self.p.out_dir.is_some() && ui.small_button("✕").clicked() { self.p.out_dir = None; }
                }); ui.end_row();
            });
            if ui.button(tr(en, "reset")).clicked() { let keep = (self.p.en, self.p.dark, self.p.usage.clone()); self.p = Prefs { en: keep.0, dark: keep.1, usage: keep.2, first_run_done: true, ..Default::default() }; }
        });
        self.show_settings = open;

        // ---- motorlar ----
        let mut open = self.show_engines;
        egui::Window::new(self.t("engines")).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(RichText::new(self.t("enghint")).weak());
            ui.separator();
            for e in core::engines::status() {
                ui.horizontal(|ui| {
                    ui.label(&e.title);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if e.ready { ui.add_enabled(false, egui::Button::new(self.t("ok"))); }
                        else if e.auto {
                            if ui.add_enabled(!self.busy, egui::Button::new(self.t("get"))).clicked() {
                                self.busy = true; self.progress = (0, 1, 0.0); self.cancel.store(false, Ordering::Relaxed);
                                let (name, tx, cancel, c) = (e.name.clone(), self.tx.clone(), self.cancel.clone(), ctx.clone());
                                std::thread::spawn(move || {
                                    let (t2, c2) = (tx.clone(), c.clone());
                                    let cx = Ctx { progress: Arc::new(move |f| { let _ = t2.send(Msg::Progress { index: 0, total: 1, frac: f }); c2.request_repaint(); }), cancel };
                                    let _ = tx.send(Msg::Engine(core::engines::ensure(&name, &cx).map(|_| ())));
                                    c.request_repaint();
                                });
                            }
                        } else if let Some(l) = &e.link { if ui.button(self.t("setup")).clicked() { shell::open(l); } }
                    });
                });
            }
        });
        self.show_engines = open;
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--uninstall") { install::uninstall(); return Ok(()); }
    if let Some(code) = shell::cli(&args) { std::process::exit(code); }
    shell::refresh_menu_if_moved();

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default();
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Morph").with_inner_size([720.0, 560.0])
            .with_min_inner_size([480.0, 420.0]).with_icon(icon).with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("Morph", opts, Box::new(|cc| {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Ok(Box::new(App::new(cc)))
    }))
}

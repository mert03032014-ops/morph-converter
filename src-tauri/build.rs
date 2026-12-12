//! Derlemeden önce arayüzü (ui/ — Rust) WebAssembly'ye derler ve ui-dist/ klasörüne koyar.
//! Repoda HTML/JS dosyası yoktur; açılış sayfası da burada üretilir.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let dist = root.join("ui-dist");
    println!("cargo:rerun-if-changed=../ui/src");
    println!("cargo:rerun-if-changed=../ui/Cargo.toml");

    // 1) arayüzü wasm'a derle (ayrı hedef klasör: dıştaki derlemeyle kilitlenmesin)
    let target_dir = root.join("target").join("ui");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(&root)
        .args(["build", "-p", "morph-ui", "--release", "--target", "wasm32-unknown-unknown", "--target-dir"])
        .arg(&target_dir);
    for v in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_TARGET", "CARGO_TARGET_DIR", "CARGO_MAKEFLAGS"] { cmd.env_remove(v); }
    let ok = cmd.status().expect("cargo çalıştırılamadı").success();
    assert!(ok, "Arayüz derlenemedi. Gerekirse: rustup target add wasm32-unknown-unknown");

    // 2) wasm-bindgen ile tarayıcıya hazırla
    let wasm = target_dir.join("wasm32-unknown-unknown/release/morph_ui.wasm");
    let _ = std::fs::remove_dir_all(&dist);
    std::fs::create_dir_all(&dist).unwrap();
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path(&wasm)
        .web(true).unwrap()
        .typescript(false)
        .generate(&dist)
        .expect("wasm-bindgen başarısız");

    // 3) açılış sayfası (içeriği tamamen Rust'tan gelir)
    std::fs::write(dist.join("index.html"),
        "<!DOCTYPE html><html><head><meta charset=\"UTF-8\"><title>Morph</title></head><body>\
         <script type=\"module\">import init from './morph_ui.js'; init({ module_or_path: './morph_ui_bg.wasm' });</script></body></html>").unwrap();

    tauri_build::build()
}

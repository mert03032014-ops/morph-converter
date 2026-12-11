//! morph-converter: open-source universal file converter.
//!
//! Skeleton only. Usage (planned): `morph-converter <input> <target-format>`
//! The original file is never touched; a converted copy is written next to it.

use std::env;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [input, target] = args.as_slice() else {
        eprintln!("Kullanım / Usage: morph-converter <dosya> <hedef-format>");
        return ExitCode::from(2);
    };

    let input = Path::new(input);
    if !input.is_file() {
        eprintln!("Dosya bulunamadı / File not found: {}", input.display());
        return ExitCode::from(1);
    }

    let source = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("?")
        .to_lowercase();
    let output = input.with_extension(target.to_lowercase());

    eprintln!(
        "{source} -> {target} dönüşümü henüz yok / not implemented yet (çıktı / output: {})",
        output.display()
    );
    ExitCode::from(1)
}

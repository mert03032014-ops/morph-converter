//! Kendini açan EXE: kendi dosyasının sonundaki zip'i, yanına aynı adlı klasöre açar.
#![windows_subsystem = "windows"]
use std::io::Cursor;
use std::path::PathBuf;

fn main() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Ok(data) = std::fs::read(&exe) else { return };
    let n = data.len();
    if n < 16 || &data[n - 8..] != b"DONUSFX1" { return; }
    let zl = u64::from_le_bytes(data[n - 16..n - 8].try_into().unwrap()) as usize;
    let Some(zip) = data.get(n - 16 - zl..n - 16) else { return };
    let dir = exe.parent().unwrap_or(std::path::Path::new("."));
    let stem = exe.file_stem().and_then(|s| s.to_str()).unwrap_or("arsiv");
    let target: PathBuf = (0..).map(|i| if i == 0 { dir.join(stem) } else { dir.join(format!("{stem} ({i})")) })
        .find(|p| !p.exists()).unwrap();
    if let Ok(mut a) = zip::ZipArchive::new(Cursor::new(zip)) {
        if a.extract(&target).is_ok() {
            let _ = std::process::Command::new("explorer").arg(&target).spawn();
        }
    }
}

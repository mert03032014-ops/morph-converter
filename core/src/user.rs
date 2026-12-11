//! Kodsuz tarifler: program klasöründeki ya da veri klasöründeki `tarifler/*.toml`.
//!
//! ```toml
//! [[tarif]]
//! ad = "WAV (telefon kalitesi)"
//! girdi = ["mp3", "wav"]
//! cikti = "wav"
//! motor = "ffmpeg"
//! komut = ["-i", "{girdi}", "-ar", "8000", "-ac", "1", "-y", "{cikti}"]
//! ```

use crate::{t, Ctx, Recipe, Result};
use std::path::{Path, PathBuf};

#[derive(serde::Deserialize, Clone)]
pub struct UserRecipe { pub ad: String, pub girdi: Vec<String>, pub cikti: String, pub motor: String, pub komut: Vec<String> }
#[derive(serde::Deserialize)]
struct File { tarif: Vec<UserRecipe> }

pub fn dirs() -> Vec<PathBuf> {
    let mut v = vec![crate::engines::data_dir().parent().unwrap_or(Path::new(".")).join("tarifler")];
    if let Some(d) = std::env::current_exe().ok().and_then(|x| x.parent().map(|d| d.join("tarifler"))) { v.push(d); }
    v
}

pub fn all() -> Vec<UserRecipe> {
    let mut v = Vec::new();
    for d in dirs() {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        let mut files: Vec<_> = rd.flatten().map(|x| x.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        files.sort();
        for f in files {
            if let Some(x) = std::fs::read_to_string(&f).ok().and_then(|s| toml::from_str::<File>(&s).ok()) { v.extend(x.tarif); }
        }
    }
    v
}

pub fn recipes_for(ext: &str) -> Vec<Recipe> {
    all().iter().enumerate().filter(|(_, r)| r.girdi.iter().any(|g| g.eq_ignore_ascii_case(ext)))
        .map(|(i, r)| Recipe { id: format!("user:{i}"), label: r.ad.clone(), ext: r.cikti.clone() }).collect()
}

pub fn run(src: &Path, out: &Path, idx: &str, ctx: &Ctx) -> Result<()> {
    let r = idx.parse::<usize>().ok().and_then(|i| all().get(i).cloned()).ok_or_else(|| t("Tarif bulunamadı", "Recipe not found"))?;
    let (si, so) = (src.display().to_string(), out.display().to_string());
    let args: Vec<String> = r.komut.iter().map(|a| a.replace("{girdi}", &si).replace("{cikti}", &so)).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    crate::engines::run(&r.motor, &refs, ctx)
}

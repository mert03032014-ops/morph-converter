//! FFmpeg ile video/ses/altyazı: kalite, boyut, kırpma, hedef MB, gerçek ilerleme.

use crate::{e, engines, s, t, Ctx, Options, Result};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;

fn duration(src: &Path, ctx: &Ctx) -> Option<f64> {
    let exe = engines::ensure("ffmpeg", ctx).ok()?;
    let o = engines::command(&exe).args(["-hide_banner", "-i", src.to_str()?]).output().ok()?;
    let txt = String::from_utf8_lossy(&o.stderr);
    let d = txt.split("Duration: ").nth(1)?.split(',').next()?;
    let p: Vec<f64> = d.split(':').filter_map(|x| x.trim().parse().ok()).collect();
    (p.len() == 3).then(|| p[0] * 3600.0 + p[1] * 60.0 + p[2])
}

/// FFmpeg'i ilerleme okuyarak çalıştırır.
fn run(src: &Path, mut args: Vec<String>, opt: &Options, ctx: &Ctx) -> Result<()> {
    let exe = engines::ensure("ffmpeg", ctx)?;
    let mut total = duration(src, ctx).unwrap_or(0.0);
    if let Some(end) = opt.trim_end { total = total.min(end).max(0.0); }
    if let Some(st) = opt.trim_start { total = (total - st).max(0.0); }
    let mut full: Vec<String> = vec!["-hide_banner".into(), "-loglevel".into(), "error".into(), "-nostats".into(),
        "-progress".into(), "pipe:1".into()];
    if let Some(st) = opt.trim_start { full.extend(["-ss".into(), st.to_string()]); }
    if let Some(en) = opt.trim_end { full.extend(["-to".into(), en.to_string()]); }
    full.extend(["-i".into(), s(src)?.into()]);
    full.append(&mut args);
    let mut child = engines::command(&exe).args(&full).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|x| format!("ffmpeg: {x}"))?;
    let out = child.stdout.take().unwrap();
    let p = ctx.progress.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(|l| l.ok()) {
            if let Some(us) = line.strip_prefix("out_time_us=").and_then(|x| x.parse::<f64>().ok()) {
                if total > 0.0 { p((us / 1e6 / total).clamp(0.0, 0.99) as f32); }
            }
        }
    });
    engines::wait(child, ctx)
}

fn scale(opt: &Options) -> Option<String> {
    opt.max_size.map(|m| format!("scale='if(gt(iw,ih),min({m},iw),-2)':'if(gt(iw,ih),-2,min({m},ih))'"))
}

pub fn convert(src: &Path, out: &Path, to: &str, opt: &Options, ctx: &Ctx) -> Result<()> {
    let q = opt.quality.clamp(1, 100) as f32;
    let mut a: Vec<String> = Vec::new();
    let audio_only = matches!(to, "mp3" | "wav" | "flac" | "ogg" | "m4a" | "opus" | "aiff");
    let subs = matches!(to, "srt" | "vtt" | "ass");
    if subs { a.extend(["-map".into(), "0:s:0".into()]); }
    else if audio_only {
        a.push("-vn".into());
        let kbps = (64.0 + q / 100.0 * 256.0) as u32; // 64..320
        match to { "mp3" | "ogg" | "m4a" | "opus" => a.extend(["-b:a".into(), format!("{kbps}k")]), _ => {} }
    } else {
        if let Some(sc) = scale(opt) { a.extend(["-vf".into(), sc]); }
        if let Some(mb) = opt.target_mb {
            // hedef boyut: bitrate = boyut / süre (sesi 128k sayarak)
            let d = duration(src, ctx).ok_or_else(|| t("Video süresi okunamadı", "Couldn't read duration"))?;
            let d = opt.trim_end.unwrap_or(d).min(d) - opt.trim_start.unwrap_or(0.0);
            let kbps = ((mb * 8192.0 / d.max(1.0) as f32) - 128.0).max(100.0) as u32;
            a.extend(["-b:v".into(), format!("{kbps}k"), "-maxrate".into(), format!("{kbps}k"),
                "-bufsize".into(), format!("{}k", kbps * 2), "-b:a".into(), "128k".into()]);
        } else if matches!(to, "mp4" | "mkv" | "mov") {
            let crf = (51.0 - q / 100.0 * 33.0) as u32; // kalite 100 → crf 18
            a.extend(["-crf".into(), crf.to_string()]);
        } else if to == "webm" {
            let crf = (63.0 - q / 100.0 * 40.0) as u32;
            a.extend(["-crf".into(), crf.to_string(), "-b:v".into(), "0".into()]);
        }
    }
    a.extend(["-y".into(), s(out)?.into()]);
    run(src, a, opt, ctx)
}

pub fn gif(src: &Path, out: &Path, opt: &Options, ctx: &Ctx) -> Result<()> {
    let vf = format!("fps={},scale={}:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse", opt.gif_fps.max(1), opt.gif_width.max(16));
    run(src, vec!["-vf".into(), vf, "-y".into(), s(out)?.into()], opt, ctx)
}

/// Klasördeki fotoğraflardan slayt videosu (her biri 3 sn).
pub fn slideshow(dir: &Path, out: &Path, ctx: &Ctx) -> Result<()> {
    let mut imgs: Vec<_> = walkdir::WalkDir::new(dir).max_depth(1).into_iter().flatten().map(|d| d.into_path())
        .filter(|p| p.is_file() && matches!(crate::real_ext(p).as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp")).collect();
    imgs.sort();
    if imgs.is_empty() { return Err(t("Klasörde fotoğraf yok", "No photos in folder")); }
    let list = std::env::temp_dir().join(format!("donustur-slayt-{}.txt", std::process::id()));
    let mut txt = String::new();
    for p in &imgs { txt += &format!("file '{}'\nduration 3\n", p.display().to_string().replace('\'', "'\\''")); }
    txt += &format!("file '{}'\n", imgs.last().unwrap().display().to_string().replace('\'', "'\\''"));
    std::fs::write(&list, txt).map_err(e)?;
    let exe = engines::ensure("ffmpeg", ctx)?;
    let child = engines::command(&exe).args(["-hide_banner", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", s(&list)?,
        "-vf", "scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,format=yuv420p",
        "-r", "30", "-y", s(out)?]).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(e)?;
    let r = engines::wait(child, ctx);
    let _ = std::fs::remove_file(list);
    r
}

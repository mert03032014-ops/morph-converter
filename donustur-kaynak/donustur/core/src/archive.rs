//! Arşivler: zip, 7z, tar, tar.gz, gz; paketleme, açma, kendini açan EXE.

use crate::{e, t, Ctx, Result};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

fn files_of(src: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(src).into_iter().flatten().map(|d| d.into_path()).collect()
}
fn rel(base: &Path, p: &Path) -> String { p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/") }

/// Dosya/klasörü arşivle.
pub fn pack(src: &Path, out: &Path, fmt: &str, ctx: &Ctx) -> Result<()> {
    let base = src.parent().unwrap_or(Path::new("")).to_path_buf();
    let all = files_of(src);
    let n = all.len().max(1) as f32;
    match fmt {
        "zip" => {
            let mut w = zip::ZipWriter::new(fs::File::create(out).map_err(e)?);
            let opt = zip::write::SimpleFileOptions::default().large_file(true);
            for (i, p) in all.iter().enumerate() {
                ctx.check()?;
                if p.is_dir() { w.add_directory(rel(&base, p), opt).map_err(e)?; }
                else { w.start_file(rel(&base, p), opt).map_err(e)?; std::io::copy(&mut fs::File::open(p).map_err(e)?, &mut w).map_err(e)?; }
                (ctx.progress)(i as f32 / n);
            }
            w.finish().map_err(e)?;
        }
        "7z" => sevenz_rust2::compress_to_path(src, out).map_err(e)?,
        "tgz" => {
            let gz = flate2::write::GzEncoder::new(fs::File::create(out).map_err(e)?, flate2::Compression::default());
            let mut tb = tar::Builder::new(gz);
            let name = src.file_name().unwrap_or_default();
            if src.is_dir() { tb.append_dir_all(name, src).map_err(e)?; } else { tb.append_path_with_name(src, name).map_err(e)?; }
            tb.into_inner().map_err(e)?.finish().map_err(e)?;
        }
        _ => return Err("format".into()),
    }
    Ok(())
}

/// Herhangi bir arşivi klasöre aç.
pub fn unpack(src: &Path, out: &Path, ctx: &Ctx) -> Result<()> {
    fs::create_dir_all(out).map_err(e)?;
    ctx.check()?;
    match crate::real_ext(src).as_str() {
        "zip" => zip::ZipArchive::new(fs::File::open(src).map_err(e)?).map_err(e)?.extract(out).map_err(e)?,
        "7z" => sevenz_rust2::decompress_file(src, out).map_err(e)?,
        "tar" => tar::Archive::new(fs::File::open(src).map_err(e)?).unpack(out).map_err(e)?,
        "tgz" => tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(src).map_err(e)?)).unpack(out).map_err(e)?,
        "gz" => {
            let name = src.file_stem().unwrap_or_default();
            let mut d = flate2::read::GzDecoder::new(fs::File::open(src).map_err(e)?);
            std::io::copy(&mut d, &mut fs::File::create(out.join(name)).map_err(e)?).map_err(e)?;
        }
        _ => return Err(t("Bu arşiv türü desteklenmiyor", "Unsupported archive")),
    }
    Ok(())
}

/// Arşivi başka arşiv türüne çevir (geçici klasör üzerinden).
pub fn repack(src: &Path, out: &Path, fmt: &str, ctx: &Ctx) -> Result<()> {
    let tmp = std::env::temp_dir().join(format!("donustur-{}-{}", std::process::id(), fastrand()));
    let inner = tmp.join(src.file_stem().unwrap_or_default());
    let r = unpack(src, &inner, ctx).and_then(|_| pack(&inner, out, fmt, ctx));
    let _ = fs::remove_dir_all(&tmp);
    r
}
fn fastrand() -> u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) }

/// Arşivin/klasörün içindeki resimler (PDF için).
pub fn images_in(src: &Path, ctx: &Ctx) -> Result<Vec<image::DynamicImage>> {
    if crate::real_ext(src) == "zip" {
        let mut a = zip::ZipArchive::new(fs::File::open(src).map_err(e)?).map_err(e)?;
        let mut names: Vec<String> = a.file_names().map(String::from)
            .filter(|n| crate::IMAGES.contains(&crate::ext_of(Path::new(n)).as_str())).collect();
        names.sort();
        let mut v = Vec::new();
        for n in names {
            ctx.check()?;
            let mut buf = Vec::new();
            a.by_name(&n).map_err(e)?.read_to_end(&mut buf).map_err(e)?;
            if let Ok(i) = image::load_from_memory(&buf) { v.push(i); }
        }
        return Ok(v);
    }
    let tmp = std::env::temp_dir().join(format!("donustur-{}-{}", std::process::id(), fastrand()));
    let r = unpack(src, &tmp, ctx).and_then(|_| crate::img::images_in_folder(&tmp, ctx));
    let _ = fs::remove_dir_all(&tmp);
    r
}

/// Kendini açan EXE: küçük açıcı program + zip verisi + 16 baytlık imza.
/// Açıcı (sfx-stub.exe) programın bin/ klasöründe durur.
pub fn sfx(src: &Path, out: &Path, ctx: &Ctx) -> Result<()> {
    let stub = std::env::current_exe().ok().and_then(|x| x.parent().map(|d| d.join("bin").join("sfx-stub.exe")))
        .filter(|p| p.exists()).ok_or_else(|| t("sfx-stub.exe bulunamadı (bin/ klasörü)", "sfx-stub.exe missing (bin/)"))?;
    let zip_path = out.with_extension("zip.tmp");
    let r = (|| {
        if crate::real_ext(src) == "zip" { fs::copy(src, &zip_path).map_err(e)?; }
        else if src.is_dir() { pack(src, &zip_path, "zip", ctx)?; }
        else { repack(src, &zip_path, "zip", ctx)?; }
        let mut f = fs::File::create(out).map_err(e)?;
        f.write_all(&fs::read(&stub).map_err(e)?).map_err(e)?;
        let z = fs::read(&zip_path).map_err(e)?;
        f.write_all(&z).map_err(e)?;
        f.write_all(&(z.len() as u64).to_le_bytes()).map_err(e)?;
        f.write_all(b"DONUSFX1").map_err(e)
    })();
    let _ = fs::remove_file(&zip_path);
    r
}

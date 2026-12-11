//! Resim okuma/yazma: image crate + PSD + SVG + JPEG XL + (Windows) HEIC/RAW, kalite, boyut, EXIF.

use crate::{e, t, Ctx, Options, Result};
use image::{DynamicImage, ImageEncoder, RgbaImage};
use std::io::BufWriter;
use std::path::Path;

pub fn open(p: &Path) -> Result<DynamicImage> {
    let ext = crate::real_ext(p);
    match ext.as_str() {
        "psd" => {
            let d = std::fs::read(p).map_err(e)?;
            let psd = psd::Psd::from_bytes(&d).map_err(e)?;
            RgbaImage::from_raw(psd.width(), psd.height(), psd.rgba()).map(DynamicImage::ImageRgba8).ok_or_else(|| "PSD".into())
        }
        "svg" => {
            let d = std::fs::read(p).map_err(e)?;
            let mut opt = resvg::usvg::Options::default();
            opt.fontdb_mut().load_system_fonts();
            let tree = resvg::usvg::Tree::from_data(&d, &opt).map_err(e)?;
            let sz = tree.size().to_int_size();
            // küçük SVG'leri en az 1024 px'e büyüt
            let k = (1024.0 / sz.width().max(sz.height()) as f32).max(1.0);
            let (w, h) = ((sz.width() as f32 * k) as u32, (sz.height() as f32 * k) as u32);
            let mut pm = resvg::tiny_skia::Pixmap::new(w, h).ok_or("SVG")?;
            resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
            let mut img = RgbaImage::from_raw(w, h, pm.take()).ok_or("SVG")?;
            for px in img.pixels_mut() { // önçarpılmış alfayı geri al
                let a = px[3] as f32 / 255.0;
                if a > 0.0 { for c in 0..3 { px[c] = (px[c] as f32 / a).min(255.0) as u8; } }
            }
            Ok(DynamicImage::ImageRgba8(img))
        }
        "jxl" => {
            let jxl = jxl_oxide::JxlImage::builder().open(p).map_err(e)?;
            let fr = jxl.render_frame(0).map_err(e)?;
            let (w, h) = (jxl.width(), jxl.height());
            let buf = fr.image_all_channels();
            let ch = buf.channels();
            let px: Vec<u8> = buf.buf().chunks(ch).flat_map(|c| {
                let g = |i: usize| (c.get(i).copied().unwrap_or(1.0).clamp(0.0, 1.0) * 255.0).round() as u8;
                match ch { 1 => [g(0), g(0), g(0), 255], 2 => [g(0), g(0), g(0), g(1)], 3 => [g(0), g(1), g(2), 255], _ => [g(0), g(1), g(2), g(3)] }
            }).collect();
            RgbaImage::from_raw(w, h, px).map(DynamicImage::ImageRgba8).ok_or_else(|| "JXL".into())
        }
        "heic" | "heif" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "orf" | "rw2" | "raf" => wic(p),
        _ => image::open(p).or_else(|x| wic(p).map_err(|_| e(x))),
    }
}

/// Windows Görüntüleme Bileşeni: sistemde kurulu kodlayıcılarla HEIC/RAW açar.
#[cfg(windows)]
fn wic(p: &Path) -> Result<DynamicImage> {
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::*;
    let hint = || t("Bu fotoğrafı açmak için Microsoft Store'dan \"HEIF Görüntü Uzantıları\" / \"Ham Görüntü Uzantısı\"nı kurun.",
        "To open this photo, install \"HEIF Image Extensions\" / \"Raw Image Extension\" from the Microsoft Store.");
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(|_| hint())?;
        let dec = f.CreateDecoderFromFilename(&HSTRING::from(p.as_os_str()), None,
            windows::Win32::Foundation::GENERIC_READ, WICDecodeMetadataCacheOnDemand).map_err(|_| hint())?;
        let frame = dec.GetFrame(0).map_err(|_| hint())?;
        let conv = f.CreateFormatConverter().map_err(e)?;
        conv.Initialize(&frame, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).map_err(e)?;
        let (mut w, mut h) = (0, 0);
        conv.GetSize(&mut w, &mut h).map_err(e)?;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        conv.CopyPixels(std::ptr::null(), w * 4, &mut buf).map_err(e)?;
        RgbaImage::from_raw(w, h, buf).map(DynamicImage::ImageRgba8).ok_or_else(hint)
    }
}
#[cfg(not(windows))]
fn wic(_: &Path) -> Result<DynamicImage> { Err(t("Bu format şimdilik sadece Windows'ta açılabiliyor", "This format currently opens only on Windows")) }

fn resize(img: DynamicImage, opt: &Options) -> DynamicImage {
    match opt.max_size { Some(m) if img.width().max(img.height()) > m => img.resize(m, m, image::imageops::FilterType::Lanczos3), _ => img }
}

pub fn convert(src: &Path, out: &Path, to: &str, opt: &Options) -> Result<()> {
    let img = resize(open(src)?, opt);
    let q = opt.quality.clamp(1, 100);
    let w = || std::fs::File::create(out).map(BufWriter::new).map_err(e);
    match to {
        "jpg" => {
            let rgb = img.to_rgb8();
            image::codecs::jpeg::JpegEncoder::new_with_quality(w()?, q).encode_image(&rgb).map_err(e)?;
        }
        "bmp" => DynamicImage::ImageRgb8(img.to_rgb8()).save(out).map_err(e)?,
        "avif" => {
            let rgba = img.to_rgba8();
            image::codecs::avif::AvifEncoder::new_with_speed_quality(w()?, 6, q)
                .write_image(&rgba, rgba.width(), rgba.height(), image::ExtendedColorType::Rgba8).map_err(e)?;
        }
        "ico" => {
            // tek dosyada 16, 32, 48, 256 boyutları
            let frames: Vec<Vec<u8>> = [16u32, 32, 48, 256].iter().map(|&s| img.resize_to_fill(s, s, image::imageops::FilterType::Lanczos3).to_rgba8().into_raw()).collect();
            let imgs: Vec<_> = [16u32, 32, 48, 256].iter().zip(&frames)
                .map(|(&s, b)| image::codecs::ico::IcoFrame::as_png(b, s, s, image::ExtendedColorType::Rgba8)).collect::<std::result::Result<_, _>>().map_err(e)?;
            image::codecs::ico::IcoEncoder::new(w()?).encode_images(&imgs).map_err(e)?;
        }
        _ => {
            let fmt = image::ImageFormat::from_extension(to).ok_or("format")?;
            let img = if matches!(to, "gif" | "tiff" | "png" | "webp" | "qoi") { img } else { DynamicImage::ImageRgb8(img.to_rgb8()) };
            img.save_with_format(out, fmt).map_err(e)?;
        }
    }
    copy_exif(src, out);
    Ok(())
}

/// Fotoğrafın tarih/kamera/konum bilgisini (EXIF) yeni dosyaya taşır (jpg/png/webp).
fn copy_exif(src: &Path, out: &Path) {
    use img_parts::{DynImage, ImageEXIF};
    let Ok(sb) = std::fs::read(src) else { return };
    let Ok(Some(si)) = DynImage::from_bytes(sb.into()) else { return };
    let Some(exif) = si.exif() else { return };
    let Ok(ob) = std::fs::read(out) else { return };
    let Ok(Some(mut oi)) = DynImage::from_bytes(ob.into()) else { return };
    oi.set_exif(Some(exif));
    if let Ok(f) = std::fs::File::create(out) { let _ = oi.encoder().write_to(f); }
}

pub fn images_in_folder(dir: &Path, ctx: &Ctx) -> Result<Vec<DynamicImage>> {
    let mut paths: Vec<_> = walkdir::WalkDir::new(dir).into_iter().flatten().map(|d| d.into_path())
        .filter(|p| p.is_file() && crate::detect(p) == crate::Kind::Image).collect();
    paths.sort();
    let n = paths.len().max(1) as f32;
    let mut v = Vec::new();
    for (i, p) in paths.iter().enumerate() {
        ctx.check()?;
        if let Ok(x) = open(p) { v.push(x); }
        (ctx.progress)(i as f32 / n * 0.8);
    }
    Ok(v)
}

/// Arayüz önizlemesi için küçük PNG (base64).
pub fn thumbnail_png(p: &Path, size: u32) -> Option<Vec<u8>> {
    let img = open(p).ok()?.thumbnail(size, size);
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

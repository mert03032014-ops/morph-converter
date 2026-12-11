//! Bağımlılıksız küçük PDF yazıcı: her resim bir sayfa (JPEG olarak gömülür).

use std::io::Write;
use std::path::Path;

pub fn write_images(imgs: &[image::DynamicImage], out: &Path, quality: u8) -> Result<(), String> {
    let mut objs: Vec<Vec<u8>> = Vec::new(); // obj 1 = katalog, 2 = sayfalar
    objs.push(Vec::new());
    objs.push(Vec::new());
    let mut kids = Vec::new();
    for img in imgs {
        let rgb = img.to_rgb8();
        let (w, h) = rgb.dimensions();
        let mut jpg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, quality.clamp(1, 100))
            .encode_image(&rgb).map_err(|e| e.to_string())?;
        let (pw, ph) = (w as f32 * 0.75, h as f32 * 0.75);
        let img_id = objs.len() + 1;
        let mut o = format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", jpg.len()).into_bytes();
        o.extend_from_slice(&jpg);
        o.extend_from_slice(b"\nendstream");
        objs.push(o);
        let draw = format!("q {pw} 0 0 {ph} 0 0 cm /Im Do Q");
        objs.push(format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()).into_bytes());
        let content_id = img_id + 1;
        kids.push(objs.len() + 1);
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw} {ph}] /Resources << /XObject << /Im {img_id} 0 R >> >> /Contents {content_id} 0 R >>").into_bytes());
    }
    objs[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    let k: Vec<String> = kids.iter().map(|i| format!("{i} 0 R")).collect();
    objs[1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", k.join(" "), kids.len()).into_bytes();

    let mut buf = b"%PDF-1.4\n".to_vec();
    let mut offs = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offs.push(buf.len());
        write!(buf, "{} 0 obj\n", i + 1).unwrap();
        buf.extend_from_slice(o);
        buf.extend_from_slice(b"\nendobj\n");
    }
    let xref = buf.len();
    write!(buf, "xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).unwrap();
    for o in offs { write!(buf, "{o:010} 00000 n \n").unwrap(); }
    write!(buf, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).unwrap();
    std::fs::write(out, buf).map_err(|e| e.to_string())
}

/// PDF'i oku (PDFium): her sayfayı resim olarak klasöre ya da metni TXT'ye.
pub fn from_pdf(src: &Path, out: &Path, to: &str, ctx: &crate::Ctx) -> Result<(), String> {
    use pdfium_render::prelude::*;
    let lib = crate::engines::ensure("pdfium", ctx)?;
    let pdfium = Pdfium::new(Pdfium::bind_to_library(&lib).map_err(|e| e.to_string())?);
    let doc = pdfium.load_pdf_from_file(src, None).map_err(|e| e.to_string())?;
    let n = doc.pages().len().max(1) as f32;
    if to == "txt" {
        let mut txt = String::new();
        for p in doc.pages().iter() {
            ctx.check()?;
            txt += &p.text().map_err(|e| e.to_string())?.all();
            txt += "\n\n";
        }
        return std::fs::write(out, txt).map_err(|e| e.to_string());
    }
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let cfg = PdfRenderConfig::new().set_target_width(2000).set_maximum_height(2800);
    for (i, p) in doc.pages().iter().enumerate() {
        ctx.check()?;
        let img = p.render_with_config(&cfg).map_err(|e| e.to_string())?.as_image();
        let f = out.join(format!("sayfa-{:03}.{to}", i + 1));
        let img = if to == "jpg" { image::DynamicImage::ImageRgb8(img.to_rgb8()) } else { img };
        img.save(&f).map_err(|e| e.to_string())?;
        (ctx.progress)((i + 1) as f32 / n * 0.99);
    }
    Ok(())
}

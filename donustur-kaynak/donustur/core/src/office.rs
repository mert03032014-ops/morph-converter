//! LibreOffice ile Office ⇄ PDF / Excel ⇄ CSV / PDF → Word.

use crate::{e, engines, s, Ctx, Result};
use std::path::Path;

pub fn convert(src: &Path, out: &Path, to: &str, ctx: &Ctx) -> Result<()> {
    let tmp = std::env::temp_dir().join(format!("donustur-lo-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(e)?;
    // ayrı profil: açık LibreOffice penceresi varsa çakışmasın
    let profile = format!("-env:UserInstallation=file:///{}", tmp.join("profil").display().to_string().replace('\\', "/"));
    let pdf_in = crate::real_ext(src) == "pdf";
    let filter = match (to, pdf_in) { ("docx", true) => "docx:MS Word 2007 XML", (x, _) => x };
    let mut args = vec![profile.as_str(), "--headless"];
    if pdf_in { args.push("--infilter=writer_pdf_import"); }
    args.extend(["--convert-to", filter, "--outdir", s(&tmp)?, s(src)?]);
    let r = engines::run("soffice", &args, ctx).and_then(|_| {
        let made = std::fs::read_dir(&tmp).map_err(e)?.flatten().map(|x| x.path())
            .find(|p| p.is_file()).ok_or("LibreOffice çıktı üretmedi")?;
        std::fs::rename(&made, out).or_else(|_| std::fs::copy(&made, out).map(|_| ())).map_err(e)
    });
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

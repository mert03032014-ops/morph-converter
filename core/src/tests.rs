use super::*;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}
fn c(p: &Path, id: &str) -> PathBuf { convert(p, id, &Options::default(), &Ctx::silent()).unwrap_or_else(|x| panic!("{id}: {x}")) }
fn no_tmp(d: &Path) { assert!(fs::read_dir(d).unwrap().flatten().all(|x| !x.file_name().to_string_lossy().contains("morph-tmp"))); }

#[test]
fn image_everything() {
    let d = dir("dn_img");
    let src = d.join("kare.png");
    image::RgbaImage::from_pixel(300, 200, image::Rgba([255, 140, 66, 255])).save(&src).unwrap();
    for rc in recipes_for(&src) { if rc.id != "sfx" { assert!(c(&src, &rc.id).exists(), "{}", rc.id); } }
    // kalite + boyut
    let o = Options { quality: 40, max_size: Some(100), ..Default::default() };
    let small = convert(&src, "img:jpg", &o, &Ctx::silent()).unwrap();
    assert_eq!(image::open(&small).unwrap().width(), 100);
    // ICO çok boyutlu
    let ico = d.join("kare.ico");
    assert!(fs::metadata(&ico).unwrap().len() > 1000);
    no_tmp(&d);
}

#[test]
fn wrong_extension_detected() {
    let d = dir("dn_magic");
    let src = d.join("aslinda-png.jpg");
    image::RgbaImage::from_pixel(10, 10, image::Rgba([0, 0, 0, 255])).save_with_format(&src, image::ImageFormat::Png).unwrap();
    assert_eq!(real_ext(&src), "png");
    let noext = d.join("uzantisiz");
    fs::copy(&src, &noext).unwrap();
    assert_eq!(detect(&noext), Kind::Image);
}

#[test]
fn svg_to_png() {
    let d = dir("dn_svg");
    let src = d.join("daire.svg");
    fs::write(&src, r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><circle cx="32" cy="32" r="30" fill="orange"/></svg>"#).unwrap();
    let png = c(&src, "img:png");
    assert_eq!(image::open(png).unwrap().width(), 1024);
}

#[test]
fn archives_roundtrip() {
    let d = dir("dn_arc");
    let f = d.join("klasor");
    fs::create_dir_all(&f).unwrap();
    image::RgbaImage::from_pixel(20, 20, image::Rgba([9, 9, 9, 255])).save(f.join("a.png")).unwrap();
    fs::write(f.join("not.txt"), "merhaba").unwrap();
    let z = c(&f, "pack:zip");
    let s7 = c(&z, "repack:7z");
    let tg = c(&s7, "repack:tgz");
    let back = c(&tg, "unpack");
    assert!(back.join("klasor").join("not.txt").exists() || back.join("not.txt").exists() || walkdir::WalkDir::new(&back).into_iter().flatten().any(|x| x.file_name() == "not.txt"));
    assert!(c(&z, "pdf:archive").exists());
    assert!(c(&f, "pdf:folder").exists());
    no_tmp(&d);
}

#[test]
fn mesh_roundtrip() {
    let d = dir("dn_mesh");
    let src = d.join("kup.obj");
    fs::write(&src, "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
    let glb = c(&src, "mesh:glb");
    let stl = c(&glb, "mesh:stl");
    let ply = c(&stl, "mesh:ply");
    let m = mesh::read(&c(&ply, "mesh:obj")).unwrap();
    assert_eq!((m.v.len(), m.f.len()), (4, 2));
}

#[test]
fn data_roundtrip() {
    let d = dir("dn_data");
    let src = d.join("liste.csv");
    fs::write(&src, "ad,yas\nMert,20\nAli,30\n").unwrap();
    let j = c(&src, "data:json");
    assert!(fs::read_to_string(&j).unwrap().contains("\"yas\": 20"));
    let y = c(&j, "data:yaml");
    let tm = c(&y, "data:toml");
    let j2 = c(&tm, "data:json");
    let back = c(&j2, "data:csv");
    assert!(fs::read_to_string(back).unwrap().contains("Mert,20"));
}

#[test]
fn font_roundtrip() {
    // en küçük geçerli sfnt: tek tablo
    let d = dir("dn_font");
    let mut f = vec![0, 1, 0, 0, 0, 1, 0, 16, 0, 0, 0, 0];
    f.extend(b"test"); f.extend(0u32.to_be_bytes()); f.extend(28u32.to_be_bytes()); f.extend(8u32.to_be_bytes());
    f.extend(b"ABCDABCD");
    let src = d.join("yazi.ttf");
    fs::write(&src, &f).unwrap();
    let w = c(&src, "font:woff");
    let back = c(&w, "font:sfnt");
    let b = fs::read(back).unwrap();
    assert!(b.windows(8).any(|x| x == b"ABCDABCD"));
}

#[test]
fn bad_input_leaves_nothing() {
    let d = dir("dn_bad");
    let src = d.join("bozuk.png");
    fs::write(&src, b"bu bir resim degil").unwrap();
    assert!(convert(&src, "img:jpg", &Options::default(), &Ctx::silent()).is_err());
    assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
}

#[test]
fn cancel_works() {
    let d = dir("dn_cancel");
    let f = d.join("k");
    fs::create_dir_all(&f).unwrap();
    for i in 0..5 { fs::write(f.join(format!("{i}.txt")), "x").unwrap(); }
    let ctx = Ctx::silent();
    ctx.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(convert(&f, "pack:zip", &Options::default(), &ctx).is_err());
    no_tmp(&d);
    assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
}

#[test]
fn user_recipes_parse() {
    let r: Vec<user::UserRecipe> = toml::from_str::<toml::Value>("[[tarif]]\nad='x'\ngirdi=['mp3']\ncikti='wav'\nmotor='ffmpeg'\nkomut=['-i','{girdi}','{cikti}']")
        .unwrap()["tarif"].clone().try_into().unwrap();
    assert_eq!(r[0].cikti, "wav");
}

/// Gerçek motorlarla (FFmpeg/Pandoc/PDFium kuruluysa) uçtan uca deneme.
#[test]
fn engines_end_to_end() {
    if engines::find("ffmpeg").is_none() { return; }
    let d = dir("dn_eng");
    let v = d.join("video.mp4");
    std::process::Command::new("ffmpeg").args(["-loglevel", "error", "-f", "lavfi", "-i", "testsrc=duration=6:size=640x360:rate=25",
        "-f", "lavfi", "-i", "sine=duration=6", "-shortest", "-y", v.to_str().unwrap()]).status().unwrap();
    let prog = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let p2 = prog.clone();
    let ctx = Ctx { progress: std::sync::Arc::new(move |x| p2.lock().unwrap().push(x)), cancel: Default::default() };
    let o = Options { trim_start: Some(1.0), trim_end: Some(4.0), max_size: Some(320), ..Default::default() };
    let w = convert(&v, "ff:webm", &o, &ctx).unwrap();
    assert!(prog.lock().unwrap().len() > 2, "ilerleme gelmedi");
    let small = convert(&v, "ff:mkv", &Options { target_mb: Some(0.2), ..Default::default() }, &Ctx::silent()).unwrap();
    assert!(fs::metadata(&small).unwrap().len() < 400_000);
    for id in ["ff:mp3", "gif:video"] { c(&v, id); }
    let _ = w;
    // altyazı
    let srt = d.join("alt.srt");
    fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,000\nMerhaba\n").unwrap();
    assert!(fs::read_to_string(c(&srt, "ff:vtt")).unwrap().contains("WEBVTT"));
    // slayt
    let f = d.join("fotolar");
    fs::create_dir_all(&f).unwrap();
    for i in 0..2 { image::RgbaImage::from_pixel(64, 48, image::Rgba([i * 100, 50, 50, 255])).save(f.join(format!("{i}.png"))).unwrap(); }
    c(&f, "vid:folder");
    // pandoc
    if engines::find("pandoc").is_some() {
        let md = d.join("not.md");
        fs::write(&md, "# Başlık\n\nMerhaba **dünya**").unwrap();
        for id in ["doc:docx", "doc:html", "doc:epub"] { c(&md, id); }
        let docx = d.join("not.docx");
        assert!(fs::read_to_string(c(&docx, "doc:md")).unwrap().contains("Başlık"));
    }
    // pdfium
    if engines::find("pdfium").is_some() {
        let pdf = c(&f, "pdf:folder");
        assert!(c(&pdf, "pdfin:png").join("sayfa-002.png").exists());
        c(&pdf, "pdfin:txt");
    }
    no_tmp(&d);
}

/// MORPH_FBX_DIR içindeki örnek binary FBX'leri dönüştürür (yoksa atlanır).
#[test]
fn fbx_to_others() {
    let Ok(src_dir) = std::env::var("MORPH_FBX_DIR") else { return };
    let d = dir("dn_fbx");
    for e in std::fs::read_dir(src_dir).unwrap().flatten() {
        let src = d.join(e.file_name());
        fs::copy(e.path(), &src).unwrap();
        assert_eq!(detect(&src), Kind::Model);
        for id in ["mesh:obj", "mesh:stl", "mesh:ply", "mesh:glb"] {
            let out = convert(&src, id, &Options::default(), &Ctx::silent()).unwrap_or_else(|x| panic!("{id}: {x}"));
            assert!(fs::metadata(&out).unwrap().len() > 100, "{id}");
        }
        let m = mesh::read(&src).unwrap();
        println!("{:?}: {} köşe, {} üçgen", e.file_name(), m.v.len(), m.f.len());
    }
}

//! İşletim sistemiyle ilgili işler: komut satırı modu, sağ tık menüsü, klasörde göster.

use morph_core::{self as core, Ctx, Options};
use std::path::Path;

const HELP: &str = "Morph — her dosyayı başka formata çevir

Kullanım:
  morph                          pencereyi aç
  morph DOSYA...                 dosyalarla pencereyi aç
  morph --list DOSYA             o dosya için dönüşümleri listele
  morph --to TARIF DOSYA...      pencere açmadan dönüştür (ör. --to img:webp foto.png)
  morph --install-menu           sağ tık menüsünü ekle
  morph --uninstall-menu         sağ tık menüsünü kaldır
";

fn console() -> bool {
    #[cfg(windows)]
    unsafe { return windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS).is_ok(); }
    #[cfg(not(windows))]
    true
}

fn alert(msg: &str) {
    #[cfg(windows)]
    unsafe {
        use windows::core::HSTRING;
        use windows::Win32::UI::WindowsAndMessaging::*;
        MessageBoxW(None, &HSTRING::from(msg), &HSTRING::from("Morph"), MB_OK | MB_ICONWARNING);
    }
    #[cfg(not(windows))]
    eprintln!("{msg}");
}

/// Komut satırı argümanlarını işler. Pencere açılmayacaksa çıkış kodunu döndürür.
pub fn cli(args: &[String]) -> Option<i32> {
    let first = args.first()?.as_str();
    match first {
        "--help" | "-h" => { if console() { println!("{HELP}"); } Some(0) }
        "--install-menu" => Some(context_menu(Some(true)).map(|_| 0).unwrap_or(1)),
        "--uninstall-menu" => Some(context_menu(Some(false)).map(|_| 0).unwrap_or(1)),
        "--list" => {
            let has = console();
            for r in core::recipes_for(Path::new(args.get(1)?)) { if has { println!("{:<16} {}", r.id, r.label); } }
            Some(0)
        }
        "--to" => {
            let id = args.get(1)?;
            let has = console();
            let mut code = 0;
            for f in &args[2..] {
                match core::convert(Path::new(f), id, &Options::default(), &Ctx::silent()) {
                    Ok(o) => if has { println!("✓ {}", o.display()) },
                    Err(e) => {
                        code = 1;
                        if has { eprintln!("✗ {f}: {e}") } else { alert(&format!("{}\n\n{}", Path::new(f).file_name().unwrap_or_default().to_string_lossy(), e.replace("NEED:", "Gerekli: "))) }
                    }
                }
            }
            Some(code)
        }
        _ => None,
    }
}

pub fn open(target: &str) {
    let (cmd, args): (&str, Vec<&str>) = if cfg!(windows) { ("explorer", vec![target]) }
        else if cfg!(target_os = "macos") { ("open", vec![target]) } else { ("xdg-open", vec![target]) };
    let _ = std::process::Command::new(cmd).args(args).spawn();
}

pub fn reveal(path: &str) {
    if cfg!(windows) {
        let _ = std::process::Command::new("explorer").arg(format!("/select,{path}")).spawn();
    } else if cfg!(target_os = "macos") {
        let _ = std::process::Command::new("open").args(["-R", path]).spawn();
    } else {
        open(&Path::new(path).parent().unwrap_or(Path::new(".")).display().to_string());
    }
}

// ---------------- Windows sağ tık menüsü ----------------
// Her dosya türüne kendi alt menüsü: Sağ tık → Dönüştür → WEBP / PDF / …
// Sadece bu kullanıcı için (HKCU), yönetici izni gerekmez.

#[cfg(windows)]
mod menu {
    use super::*;
    use winreg::{enums::*, RegKey};

    const ROOT: &str = r"Software\Classes";
    const STATE: &str = r"Software\Morph";

    fn exe() -> String { std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default() }

    fn add_menu(hk: &RegKey, base: &str, recipes: &[core::Recipe], exe: &str) -> std::io::Result<()> {
        let (k, _) = hk.create_subkey(format!(r"{base}\shell\Morph"))?;
        k.set_value("MUIVerb", &"Dönüştür")?;
        k.set_value("Icon", &exe.to_string())?;
        k.set_value("SubCommands", &"")?;
        for (i, r) in recipes.iter().enumerate() {
            let (s, _) = k.create_subkey(format!(r"shell\{i:02}"))?;
            s.set_value("MUIVerb", &r.label)?;
            let (c, _) = s.create_subkey("command")?;
            c.set_value("", &format!("\"{exe}\" --to {} \"%1\"", r.id))?;
        }
        let (s, _) = k.create_subkey(r"shell\99")?;
        s.set_value("MUIVerb", &"Diğer…  (pencerede aç)")?;
        s.set_value("CommandFlags", &0x20u32)?; // üstüne ayırıcı çizgi
        let (c, _) = s.create_subkey("command")?;
        c.set_value("", &format!("\"{exe}\" \"%1\""))
    }

    pub fn install() -> std::io::Result<()> {
        uninstall();
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        let exe = exe();
        for ext in core::known_exts() {
            let rs = core::recipes_for(Path::new(&format!("dosya.{ext}")));
            if !rs.is_empty() { add_menu(&hk, &format!(r"{ROOT}\SystemFileAssociations\.{ext}"), &rs, &exe)?; }
        }
        add_menu(&hk, &format!(r"{ROOT}\Directory"), &core::recipes_for(&std::env::temp_dir()), &exe)?;
        // tanınmayan dosyalar için
        let (k, _) = hk.create_subkey(format!(r"{ROOT}\*\shell\MorphAc"))?;
        k.set_value("", &"Morph ile aç")?;
        k.set_value("Icon", &exe)?;
        let (c, _) = k.create_subkey("command")?;
        c.set_value("", &format!("\"{exe}\" \"%1\""))?;
        let (st, _) = hk.create_subkey(STATE)?;
        st.set_value("ExePath", &exe)?;
        st.set_value("Menu", &1u32)
    }

    pub fn uninstall() {
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        for ext in core::known_exts() { for n in ["Morph", "Donustur"] { let _ = hk.delete_subkey_all(format!(r"{ROOT}\SystemFileAssociations\.{ext}\shell\{n}")); } }
        let _ = hk.delete_subkey_all(format!(r"{ROOT}\Directory\shell\Morph")); let _ = hk.delete_subkey_all(format!(r"{ROOT}\Directory\shell\Donustur"));
        let _ = hk.delete_subkey_all(format!(r"{ROOT}\*\shell\MorphAc")); let _ = hk.delete_subkey_all(format!(r"{ROOT}\*\shell\DonusturAc"));
        let _ = hk.delete_subkey_all(format!(r"{ROOT}\*\shell\Donustur")); // v0.2/v0.3 kalıntıları
        if let Ok(st) = hk.open_subkey_with_flags(STATE, KEY_WRITE) { let _ = st.set_value("Menu", &0u32); }
    }

    pub fn enabled() -> Option<String> {
        let st = RegKey::predef(HKEY_CURRENT_USER).open_subkey(STATE).ok()?;
        (st.get_value::<u32, _>("Menu").ok()? == 1).then(|| st.get_value("ExePath").unwrap_or_default())
    }

    pub fn current_exe() -> String { exe() }
}

pub fn context_menu(enable: Option<bool>) -> Result<bool, String> {
    #[cfg(windows)]
    {
        match enable {
            Some(true) => menu::install().map_err(|e| format!("Sağ tık menüsü eklenemedi: {e}"))?,
            Some(false) => menu::uninstall(),
            None => {}
        }
        Ok(menu::enabled().is_some())
    }
    #[cfg(not(windows))]
    { let _ = enable; Err("Sağ tık menüsü şimdilik sadece Windows'ta".into()) }
}

/// Program klasörü taşındıysa menüyü yeni yerle güncelle.
pub fn refresh_menu_if_moved() {
    #[cfg(windows)]
    if let Some(old) = menu::enabled() {
        if old != menu::current_exe() { let _ = menu::install(); }
    }
}

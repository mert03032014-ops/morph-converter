//! Kurulum programın kendisinde: kendini %LOCALAPPDATA%\Programs\Morph'a kopyalar,
//! Başlat menüsüne kısayol ekler, "Uygulamalar"a kaldırma kaydı yazar. Yönetici izni gerekmez.

#[cfg(windows)]
mod win {
    use std::path::PathBuf;
    use winreg::{enums::*, RegKey};
    const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Morph";

    pub fn dir() -> PathBuf {
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Programs").join("Morph")
    }
    fn start_menu() -> PathBuf {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs\Morph.lnk")
    }

    /// Başlat menüsü kısayolu (COM IShellLink, saf Rust).
    fn shortcut(target: &std::path::Path, lnk: &std::path::Path) -> windows::core::Result<()> {
        use windows::core::{Interface, HSTRING};
        use windows::Win32::System::Com::*;
        use windows::Win32::UI::Shell::*;
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(target.as_os_str()))?;
            link.SetDescription(&HSTRING::from("Morph — her dosya, tek tık"))?;
            let file: IPersistFile = link.cast()?;
            file.Save(&HSTRING::from(lnk.as_os_str()), true)
        }
    }

    pub fn installed_exe() -> PathBuf { dir().join("Morph.exe") }
    pub fn is_installed() -> bool { installed_exe().exists() }

    pub fn install() -> Result<PathBuf, String> {
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        let d = dir();
        std::fs::create_dir_all(d.join("bin")).map_err(|e| e.to_string())?;
        let exe = installed_exe();
        if me != exe { std::fs::copy(&me, &exe).map_err(|e| format!("Kopyalanamadı: {e}"))?; }
        // kendini açan EXE için açıcıyı da taşı
        if let Some(stub) = me.parent().map(|p| p.join("bin").join("sfx-stub.exe")).filter(|p| p.exists()) {
            let _ = std::fs::copy(stub, d.join("bin").join("sfx-stub.exe"));
        }
        shortcut(&exe, &start_menu()).map_err(|e| format!("Kısayol oluşturulamadı: {e}"))?;
        let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(UNINSTALL).map_err(|e| e.to_string())?;
        let e = exe.display().to_string();
        for (n, v) in [("DisplayName", "Morph".to_string()), ("DisplayVersion", env!("CARGO_PKG_VERSION").into()),
                       ("Publisher", "Morph".into()), ("DisplayIcon", e.clone()), ("UninstallString", format!("\"{e}\" --uninstall"))] {
            k.set_value(n, &v).map_err(|e| e.to_string())?;
        }
        let _ = k.set_value("NoModify", &1u32);
        Ok(exe)
    }

    pub fn uninstall() {
        let _ = crate::shell::context_menu(Some(false));
        let _ = std::fs::remove_file(start_menu());
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(UNINSTALL);
        // çalışan exe kendini silemez: kapandıktan sonra klasörü sildir
        let d = dir();
        let _ = std::process::Command::new("cmd").args(["/C", "timeout", "/t", "2", "&", "rmdir", "/s", "/q"]).arg(&d)
            .creation_flags_hidden().spawn();
    }

    trait Hidden { fn creation_flags_hidden(&mut self) -> &mut Self; }
    impl Hidden for std::process::Command {
        fn creation_flags_hidden(&mut self) -> &mut Self { use std::os::windows::process::CommandExt; self.creation_flags(0x0800_0000) }
    }
}

#[cfg(windows)]
pub use win::{install, is_installed, uninstall};

#[cfg(not(windows))]
pub fn install() -> Result<std::path::PathBuf, String> { Err("Kurulum şimdilik sadece Windows'ta".into()) }
#[cfg(not(windows))]
pub fn is_installed() -> bool { false }
#[cfg(not(windows))]
pub fn uninstall() {}

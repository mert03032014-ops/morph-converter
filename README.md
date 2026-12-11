<div align="center">

# ⇄ Morph

**Every file. One click.**
An open-source, offline, universal file converter.

*Her dosya. Tek tık. Açık kaynak, çevrimdışı çalışan evrensel dosya dönüştürücü.*

![Status](https://img.shields.io/badge/status-early%20release-orange)
![Version](https://img.shields.io/badge/version-v0.3-blue)
![Rust](https://img.shields.io/badge/Rust-Tauri-dea584)
![License](https://img.shields.io/badge/license-MIT-green)

[English](#english) · [Türkçe](#türkçe)

</div>

---

## English

### What is Morph?

Everyone has asked "how do I open this file?" Most people end up uploading their files to ad-filled converter sites. Morph does it all in one simple, offline program:

- **Drop a file, pick a format, done.** A VLC-like interface with no cluttered menus.
- **Or don't even open it:** right-click a file → **Convert → WEBP**.
- **Your original is never touched.** The converted copy is saved next to it.
- **Offline and free.** Your files never leave your computer. No ads, no account.
- **Cross-category conversions:** folder → self-extracting EXE, ZIP → PDF, PDF → Word, video → GIF.

> Morph was developed under the working name **Dönüştür** ("Convert" in Turkish), which still appears in the v0.3 code and builds.

### Status

Morph is an **early release** (v0.3).

| Area | Status |
|---|---|
| Conversion core (Rust) | ✅ Passes 11 automated tests, including real video, audio, subtitle, document and PDF conversions with FFmpeg, Pandoc and PDFium |
| On real Windows | ✅ Right-click submenu, folder → EXE and image → GIF work |
| Not yet tried on Windows | ⏳ HEIC/RAW decoding, the installer, the CLI and most formats |
| Known bug | 🐞 The UI opens in English on Turkish Windows and must be switched by hand |
| macOS and Linux | ⏳ Built by GitHub Actions, never tested |
| Code signing | ⏳ Unsigned, so Windows SmartScreen may warn |

> **Note:** the v0.3 source code has not been uploaded to this repository yet; only a starter skeleton is here for now.

Found a bug? Please [open an issue](../../issues).

### Features

- Drag and drop, one-click conversion, batch conversion
- Windows right-click submenu (**Right-click → Convert → format**), self-repairing if the app folder moves
- Real progress percentage, **Cancel**, **Show in folder**, image preview
- Friendly error messages instead of raw engine output
- File type detected by **content**, not extension
- **Safe writes:** output goes to a temp file and is renamed only on success, so no half-written files
- EXIF data preserved
- Dark and light themes, Turkish and English UI, most-used formats first
- Shortcuts: **1–9** pick a format, **Ctrl+O** open, **Esc** cancel
- Quality and resize options, **"shrink under 25 MB"** target, video trimming, GIF settings, output folder, multi-size ICO
- ~**7.5 MB** app; FFmpeg, Pandoc and PDFium are downloaded on first use
- No-admin installer, portable build, update notice

### Supported formats

| Category | Formats | Engine |
|---|---|---|
| Images | PNG, JPG, WEBP, BMP, GIF, ICO, TIFF, AVIF, JXL, SVG, PSD (read) | Built-in (Rust) |
| iPhone and RAW photos | HEIC, CR2, NEF, ARW (read) | Windows codecs |
| Video and audio | MP4, MKV, WEBM, MP3, WAV and more, video → GIF | FFmpeg |
| Subtitles | SRT, VTT, ASS | FFmpeg |
| Documents | DOCX, ODT, MD, HTML, EPUB, RTF, TXT | Pandoc |
| PDF | PDF → images, text, Word; images → PDF | PDFium, built-in |
| Office | DOCX/PPTX/XLSX ↔ PDF, Excel ↔ CSV | LibreOffice (install separately) |
| E-books | EPUB, MOBI, AZW3 | Calibre (install separately) |
| Archives | ZIP, 7Z, TAR.GZ; folder/ZIP → **self-extracting EXE** | Built-in |
| 3D models | OBJ, STL, PLY, glTF, GLB | Built-in (Rust) |
| Fonts | TTF/OTF → WOFF | Built-in |
| Data | JSON, YAML, TOML, CSV | Built-in |

> Opening HEIC requires Microsoft's **HEIF Image Extensions** from the Microsoft Store.

### Install

Builds will be published on the [Releases](../../releases) page: a no-admin installer and a portable zip. Since the app is unsigned, choose **More info → Run anyway** if SmartScreen warns.

### Build from source

```bash
cargo install tauri-cli
cargo tauri dev      # run in development mode
cargo tauri build    # build the installer
```

### Command line

```bash
donustur --to img:webp foto.png
```

> The CLI is named `donustur` in v0.3 and will become `morph`.

### Contributing: add a conversion without writing Rust

Conversions are defined as small `.toml` **recipes**: source format, target format, engine and command. Write a recipe and open a pull request. See `CONTRIBUTING.md`.

### Roadmap

- [ ] Pick the UI language from the Windows language
- [ ] Test every format on Windows with real files
- [ ] Code signing (SignPath's open-source program)
- [ ] Show in the first-level Windows 11 context menu (needs signing)
- [ ] Test macOS and Linux builds
- [ ] FBX, WOFF2, XML and game textures (DDS writing)
- [ ] Rename everything to Morph
- [ ] Publish the landing page on GitHub Pages

### Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org) (application pending). Team roles and details: [Code signing policy](CODE_SIGNING_POLICY.md). Privacy: [PRIVACY.md](PRIVACY.md), Morph sends none of your files or personal data anywhere.

### License

[MIT](LICENSE). FFmpeg, Pandoc, PDFium, LibreOffice and Calibre are separate projects under their own licenses. They are not bundled with Morph; they are downloaded on first use or installed separately.

---

## Türkçe

### Morph nedir?

"Bu dosyayı nasıl açacağım?" sorusu herkesin derdi. Çoğu insan bunun için dosyasını reklamlarla dolu sitelere yüklüyor, sıra bekliyor ve dosyasının nereye gittiğini bilmiyor.

Morph bu işi tek bir sade programda topluyor:

- **Dosyayı bırak, formatı seç, bitti.** VLC gibi sade bir arayüz, kalabalık menü yok.
- **Ya da hiç açma:** dosyaya sağ tıkla → **Dönüştür → WEBP**.
- **Orijinal dosyaya dokunulmaz.** Dönüştürülmüş kopya yanına kaydedilir.
- **Çevrimdışı ve ücretsiz.** Dosyaların bilgisayarından çıkmaz, reklam yok, hesap yok.
- **Kategoriler arası dönüşüm:** klasör → kendini açan EXE, ZIP → PDF, PDF → Word, video → GIF.

> Proje, **Dönüştür** çalışma adıyla geliştirildi. Kaynak kodda ve v0.3 sürümünde bu ad geçiyor; ad ileride Morph olarak güncellenecek.

### Durum

Morph **erken aşamada** (v0.3). Dürüst tablo şu:

| Alan | Durum |
|---|---|
| Dönüşüm çekirdeği (Rust) | ✅ 11 otomatik testten geçiyor; FFmpeg, Pandoc ve PDFium ile gerçek video, ses, altyazı, belge ve PDF dönüşümleri denendi |
| Gerçek Windows'ta | ✅ Sağ tık alt menüsü, klasör → EXE ve resim → GIF çalışıyor |
| Windows'ta henüz denenmeyenler | ⏳ HEIC/RAW açma, kurulum dosyası, komut satırı ve formatların çoğu |
| Bilinen hata | 🐞 Arayüz dili Türkçe Windows'ta İngilizce açılıyor, elle değiştirmek gerekiyor |
| Mac ve Linux | ⏳ GitHub Actions ile derleniyor, ama hiç denenmedi |
| İmza | ⏳ Program imzasız, Windows SmartScreen uyarı verebilir |

> **Not:** v0.3 kaynak kodu bu repoya henüz yüklenmedi; şu an burada yalnızca başlangıç iskeleti var.

Hata bulursan lütfen [issue aç](../../issues). Her rapor işe yarar.

### Özellikler

**Kullanım**
- Sürükle-bırak ve tek tıkla dönüştürme
- Windows sağ tık menüsü, alt menülü: **Sağ tık → Dönüştür → format**
- Program klasörü taşınırsa sağ tık menüsü kendini yeni yere göre günceller
- Toplu dönüştürme: aynı anda birden fazla dosya
- Gerçek ilerleme yüzdesi ve **İptal** butonu
- Anlaşılır hata mesajları (motorların ham teknik hataları gösterilmez)
- Dönüşüm bitince **Klasörde göster**
- Resimler için önizleme
- En çok kullandığın formatlar en öne gelir
- Açık ve karanlık tema, Türkçe ve İngilizce arayüz
- Kısayollar: **1–9** format seçer, **Ctrl+O** dosya açar, **Esc** iptal eder

**Güvenilirlik**
- Dosya türü uzantıdan değil, **içeriğinden** anlaşılır; uzantısı yanlış dosya da tanınır
- **Güvenli yazma:** çıktı önce geçici dosyaya yazılır, yalnızca başarılı olursa gerçek adına geçer. Hata olursa yarım dosya kalmaz
- Fotoğrafların EXIF bilgisi (tarih, konum) korunur

**Kurulum ve boyut**
- Yönetici izni istemeyen kurulum dosyası ve kurulumsuz taşınabilir sürüm
- Program yaklaşık **7,5 MB**. FFmpeg, Pandoc ve PDFium gibi motorlar yalnızca ilk ihtiyaçta kendiliğinden iner
- Yeni sürüm çıkınca bildirim

**Ayarlar**
- Kalite ve boyut (ör. 1080p'ye küçült)
- **"25 MB'ın altına indir"** hedefi (Discord için)
- Video kesme, GIF ayarları (fps, genişlik)
- Kayıt klasörü seçme
- Çok boyutlu ICO üretimi

### Desteklenen formatlar

| Kategori | Formatlar | Motor |
|---|---|---|
| Resim | PNG, JPG, WEBP, BMP, GIF, ICO, TIFF, AVIF, JXL, SVG, PSD (okuma) | Dahili (Rust) |
| iPhone ve RAW fotoğraf | HEIC, CR2, NEF, ARW (okuma) | Windows kod çözücüleri |
| Video ve ses | MP4, MKV, WEBM, MP3, WAV ve diğerleri, video → GIF | FFmpeg |
| Altyazı | SRT, VTT, ASS | FFmpeg |
| Belge | DOCX, ODT, MD, HTML, EPUB, RTF, TXT | Pandoc |
| PDF | PDF → resim, metin, Word; resim → PDF | PDFium, dahili |
| Office | DOCX/PPTX/XLSX ↔ PDF, Excel ↔ CSV | LibreOffice (ayrıca kurulmalı) |
| E-kitap | EPUB, MOBI, AZW3 | Calibre (ayrıca kurulmalı) |
| Arşiv | ZIP, 7Z, TAR.GZ; klasör/ZIP → **kendini açan EXE** | Dahili |
| 3D model | OBJ, STL, PLY, glTF, GLB | Dahili (Rust) |
| Yazı tipi | TTF/OTF → WOFF | Dahili |
| Veri | JSON, YAML, TOML, CSV | Dahili |

> HEIC açmak için Microsoft Store'dan **"HEIF Görüntü Uzantıları"** kurulu olmalı. Kurulu değilse Morph bunu söyler.

### Kurulum

Hazır sürümler [Releases](../../releases) sayfasında yayınlanacak:

- **Kurulum dosyası** (`.exe`): yönetici izni istemez.
- **Taşınabilir sürüm** (`.zip`): çıkar ve çalıştır.

Program imzasız olduğu için SmartScreen uyarısı çıkarsa **Ek bilgi → Yine de çalıştır** ile açabilirsin.

### Kaynaktan derleme

Gerekenler: [Rust](https://rustup.rs) ve [Tauri CLI](https://tauri.app).

```bash
cargo install tauri-cli
cargo tauri dev      # geliştirme modunda çalıştır
cargo tauri build    # kurulum dosyasını üret
```

### Komut satırı

```bash
donustur --to img:webp foto.png
```

> v0.3 kaynak kodunda komut adı `donustur`. Ad değişikliğiyle birlikte `morph` olacak.

### Katkı: kod bilmeden yeni dönüşüm ekle

Morph'a yeni bir dönüşüm eklemek için Rust bilmen gerekmiyor. Dönüşümler **tarif** adlı küçük `.toml` dosyalarıyla tanımlanıyor: hangi formattan hangisine, hangi motorla ve hangi komutla. Yeni bir tarif yazıp pull request açman yeterli.

Ayrıntılar için `CONTRIBUTING.md` dosyasına bak.

### Yol haritası

- [ ] Arayüz dilini Windows diline göre doğru seçmek
- [ ] Windows'ta tüm formatları gerçek dosyalarla test etmek
- [ ] Kod imzası (SignPath'in açık kaynak programı)
- [ ] Windows 11'in ilk sağ tık menüsünde görünmek (imza gerekiyor)
- [ ] Mac ve Linux sürümlerini denemek
- [ ] FBX, WOFF2, XML ve oyun texture'ları (DDS yazma)
- [ ] Adı her yerde Morph olarak güncellemek
- [ ] Tanıtım sayfasını GitHub Pages'te yayınlamak

### Kod imzalama politikası (Code signing policy)

Ücretsiz kod imzası [SignPath.io](https://about.signpath.io) tarafından, sertifika [SignPath Foundation](https://signpath.org) tarafından sağlanır (başvuru beklemede). Ayrıntılar: [Code signing policy](CODE_SIGNING_POLICY.md). Gizlilik: [PRIVACY.md](PRIVACY.md), Morph dosyalarını ya da kişisel verini hiçbir yere göndermez.

### Lisans

[MIT](LICENSE). FFmpeg, Pandoc, PDFium, LibreOffice ve Calibre ayrı projelerdir ve kendi lisanslarına tabidir. Morph'un içinde gelmezler, ilk ihtiyaçta indirilir ya da ayrıca kurulurlar.

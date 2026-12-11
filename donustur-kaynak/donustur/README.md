# ⇄ Dönüştür

**Her dosyayı tek tıkla başka formata çevir.** Sürükle, bırak, formatı seç — bitti.
Çevrimdışı, reklamsız, ücretsiz ve açık kaynak. · *Convert any file with one click — offline, free, open source.*

- **Sağ tık → Dönüştür → WEBP**: programı açmadan, Gezgin'den direkt
- **Toplu dönüştürme**: 100 fotoğrafı tek seferde
- **Orijinale asla dokunmaz**, yanına kopya çıkarır; hata olursa yarım dosya bırakmaz
- **Kategoriler arası**: zip → exe/pdf, klasör → video slaytı, pdf → resimler, video → gif…
- Kalite, boyut, **"25 MB'ın altına indir"**, video kesme, kayıt klasörü
- Karanlık tema · Türkçe / English · Kısayollar · Önizleme · Komut satırı

## Desteklenenler

| Tür | Girdi | Çıktı |
|---|---|---|
| Resim | png, jpg, webp, avif, bmp, gif, ico, tiff, tga, qoi, **heic**, **RAW** (cr2, nef, arw, dng…), **psd**, **svg**, **jxl**, dds, exr, hdr | png, jpg, webp, avif, bmp, gif, ico (çok boyutlu), tiff, qoi, pdf |
| Video | mp4, mkv, mov, avi, webm, flv, wmv, mpg, 3gp, ts | mp4, mkv, webm, mov, avi, mp3, wav, gif, srt |
| Ses | mp3, wav, flac, ogg, m4a, aac, opus, wma, aiff | mp3, wav, flac, ogg, m4a, opus, aiff |
| Altyazı | srt, vtt, ass | srt, vtt, ass |
| Belge | md, html, tex, rst, org, txt | docx, odt, md, html, epub, rtf, txt, pdf |
| Office | docx, doc, odt, rtf, xlsx, xls, ods, pptx, ppt, odp | pdf, docx, odt, xlsx, ods, csv, pptx, odp… |
| PDF | pdf | png/jpg (her sayfa), txt, docx |
| E-kitap | epub, mobi, azw3, fb2 | epub, mobi, azw3, fb2, pdf |
| 3D model | obj, stl, ply, gltf, glb | obj, stl, ply, glb |
| Veri | json, yaml, toml, csv | json, yaml, toml, csv |
| Yazı tipi | ttf, otf, woff | woff, ttf/otf |
| Arşiv | zip, 7z, tar, tar.gz, gz | klasör, zip, 7z, tar.gz, **exe (kendini açan)**, pdf |
| Klasör | — | zip, 7z, tar.gz, exe, pdf, mp4 (slayt) |
| Her dosya | — | zip |

Dosya türü uzantıdan değil **içeriğinden** anlaşılır; yanlış uzantılı dosyalar da çalışır.

### Motorlar
Resim, arşiv, 3D, veri, yazı tipi dönüşümleri programın içinde (Rust). Diğerleri ilk ihtiyaçta:

| Motor | Ne için | Nasıl gelir |
|---|---|---|
| FFmpeg | video, ses, altyazı | otomatik indirilir |
| Pandoc | belgeler | otomatik indirilir |
| PDFium | PDF okuma | otomatik indirilir |
| LibreOffice | Office → PDF, PDF → Word | kurulum bağlantısı verilir |
| Calibre | e-kitap | kurulum bağlantısı verilir |

HEIC ve RAW için Windows'un kendi kod çözücüleri kullanılır (Microsoft Store: *HEIF Görüntü Uzantıları*, *Ham Görüntü Uzantısı*).

## Komut satırı
```
donustur --list foto.heic
donustur --to img:webp *.png
donustur --to ff:mp3 video.mp4
```

## Kodsuz yeni dönüşüm
`tarifler/` klasörüne `.toml` dosyası koy — bkz. [ornek.toml](tarifler/ornek.toml) ve [CONTRIBUTING.md](CONTRIBUTING.md).

## Geliştirme
```bash
cargo install tauri-cli --version "^2"
cargo tauri dev
cargo test -p donustur-core
```
**Sürüm yayınlama:** `git tag v0.3.0 && git push --tags` → GitHub Actions Windows, macOS ve Linux için derler.
Güncelleme bildirimi için `src-tauri/src/main.rs` içindeki `REPO` sabitine depo adını yaz.

## Lisans
GPL-3.0-or-later

# Katkı Rehberi

Teşekkürler! Morph'a üç şekilde katkı yapabilirsin:

## 1. Kodsuz tarif ekle (en kolayı)
`tarifler/` klasörüne bir `.toml` dosyası koy. Örnek: [`tarifler/ornek.toml`](tarifler/ornek.toml).
Beğenilen tarifler varsayılan pakete eklenir — Pull Request aç.

## 2. Yeni format ekle (Rust)
1. `core/src/lib.rs` → `recipes_for`: hangi dosyada hangi buton görünecek
2. `core/src/lib.rs` → `run_recipe`: dönüşüm ne yapacak (gerekirse yeni modül)
3. `core/src/tests.rs`: en az bir test
4. `cargo test -p morph-core`

Kurallar:
- Orijinal dosyaya asla yazma; çıktıyı `out` yoluna yaz (geçici dosya/taşıma çekirdekte yapılır).
- Uzun işlerde `ctx.check()?` ile iptali, `(ctx.progress)(0..1)` ile ilerlemeyi bildir.
- Harici program gerekiyorsa `engines.rs` içindeki `ENGINES` listesine ekle.
- Hata mesajlarını `t("Türkçe", "English")` ile iki dilde yaz.

## 3. Hata bildir
Issue açarken: Windows sürümü, dosya türü, alttaki hata mesajının ekran görüntüsü.

## Geliştirme
```bash
rustup target add wasm32-unknown-unknown
cargo install tauri-cli --version "^2"
cargo tauri dev
cargo test -p morph-core
```

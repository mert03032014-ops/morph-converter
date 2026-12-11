# morph-converter

Açık kaynak, Rust ile yazılan evrensel dosya dönüştürücü.

> **EN:** An open-source universal file converter written in Rust. Drop a file, pick a target format, get a converted copy. One simple app instead of dozens of converter sites.

## Amaç

- Bir dosyayı farklı bir formata dönüştürmek, hepsi tek yerde.
- VLC gibi sade arayüz: kalabalık menü yok, dosyayı sürükle, formatı seç, tek tıkla dönüştür.
- Orijinal dosyaya dokunulmaz, dönüştürülmüş bir kopya oluşturulur.
- Uzun vadede kategoriler arası dönüşümler (ör. arşiv → PDF).

## Durum

Erken aşama: şu an sadece proje iskeleti var, henüz dönüşüm yok.

## Derleme

```bash
cargo build --release
./target/release/morph-converter <dosya> <hedef-format>
```

## Lisans

[MIT](LICENSE)

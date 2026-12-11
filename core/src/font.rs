//! Yazı tipi: TTF/OTF ⇄ WOFF (1.0, zlib sıkıştırmalı tablolar).

use crate::{e, t, Result};
use std::io::{Read, Write};
use std::path::Path;

fn u16b(d: &[u8], o: usize) -> u16 { u16::from_be_bytes([d[o], d[o + 1]]) }
fn u32b(d: &[u8], o: usize) -> u32 { u32::from_be_bytes(d[o..o + 4].try_into().unwrap()) }
fn pad4(v: &mut Vec<u8>) { while v.len() % 4 != 0 { v.push(0); } }

pub fn convert(src: &Path, out: &Path) -> Result<()> {
    let d = std::fs::read(src).map_err(e)?;
    let bad = || t("Yazı tipi dosyası bozuk", "Font file is damaged");
    if d.len() < 12 { return Err(bad()); }
    let res = if &d[..4] == b"wOFF" { from_woff(&d) } else { to_woff(&d) };
    std::fs::write(out, res.ok_or_else(bad)?).map_err(e)
}

fn to_woff(d: &[u8]) -> Option<Vec<u8>> {
    let n = u16b(d, 4) as usize;
    let mut tables = Vec::new();
    for i in 0..n {
        let o = 12 + i * 16;
        let (tag, sum, off, len) = (u32b(d, o), u32b(d, o + 4), u32b(d, o + 8) as usize, u32b(d, o + 12) as usize);
        let raw = d.get(off..off + len)?;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        z.write_all(raw).ok()?;
        let comp = z.finish().ok()?;
        tables.push((tag, sum, len, if comp.len() < len { comp } else { raw.to_vec() }));
    }
    let mut body = Vec::new();
    let mut dir = Vec::new();
    let start = 44 + n * 20;
    for (tag, sum, len, data) in &tables {
        let off = start + body.len();
        for x in [*tag, off as u32, data.len() as u32, *len as u32, *sum] { dir.extend(x.to_be_bytes()); }
        body.extend(data);
        pad4(&mut body);
    }
    let sfnt_size: usize = 12 + n * 16 + tables.iter().map(|t| (t.2 + 3) & !3).sum::<usize>();
    let total = start + body.len();
    let mut h = Vec::new();
    h.extend(b"wOFF"); h.extend(&d[..4]);
    h.extend((total as u32).to_be_bytes()); h.extend((n as u16).to_be_bytes()); h.extend([0, 0]);
    h.extend((sfnt_size as u32).to_be_bytes()); h.extend([0, 1, 0, 0]);
    h.extend([0u8; 20]); // meta + priv yok
    h.extend(dir); h.extend(body);
    Some(h)
}

fn from_woff(d: &[u8]) -> Option<Vec<u8>> {
    let flavor = &d[4..8];
    let n = u16b(d, 12) as usize;
    let mut tables = Vec::new();
    for i in 0..n {
        let o = 44 + i * 20;
        let (tag, off, clen, olen, sum) = (u32b(d, o), u32b(d, o + 4) as usize, u32b(d, o + 8) as usize, u32b(d, o + 12) as usize, u32b(d, o + 16));
        let c = d.get(off..off + clen)?;
        let data = if clen < olen { let mut v = Vec::new(); flate2::read::ZlibDecoder::new(c).read_to_end(&mut v).ok()?; v } else { c.to_vec() };
        tables.push((tag, sum, data));
    }
    let mut es = 0; while (1 << (es + 1)) <= n { es += 1; }
    let sr = (1u16 << es) * 16;
    let mut out = flavor.to_vec();
    out.extend((n as u16).to_be_bytes()); out.extend(sr.to_be_bytes()); out.extend((es as u16).to_be_bytes());
    out.extend(((n as u16) * 16 - sr).to_be_bytes());
    let mut off = 12 + n * 16;
    let mut body = Vec::new();
    for (tag, sum, data) in &tables {
        for x in [*tag, *sum, off as u32, data.len() as u32] { out.extend(x.to_be_bytes()); }
        body.extend(data); pad4(&mut body);
        off = 12 + n * 16 + body.len();
    }
    out.extend(body);
    Some(out)
}

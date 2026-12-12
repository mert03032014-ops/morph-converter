//! Bağımlılıksız 3D model dönüştürücü: OBJ, STL (ascii/binary), PLY (ascii/binary LE).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

#[derive(Default)]
pub struct Mesh { pub v: Vec<[f32; 3]>, pub f: Vec<[u32; 3]> }

type R<T> = Result<T, String>;

pub fn read(p: &Path) -> R<Mesh> {
    let data = std::fs::read(p).map_err(|e| e.to_string())?;
    let m = match super::ext_of(p).as_str() {
        "obj" => read_obj(&String::from_utf8_lossy(&data))?,
        "stl" => read_stl(&data)?,
        "ply" => read_ply(&data)?,
        "gltf" | "glb" => read_gltf(p)?,
        "fbx" => read_fbx(p)?,
        _ => return Err("Desteklenmeyen model".into()),
    };
    if m.f.is_empty() { return Err("Modelde yüzey bulunamadı".into()); }
    Ok(m)
}

pub fn write(m: &Mesh, p: &Path, ext: &str) -> R<()> {
    let bytes = match ext {
        "obj" => {
            let mut s = String::from("# Morph\n");
            for v in &m.v { writeln!(s, "v {} {} {}", v[0], v[1], v[2]).unwrap(); }
            for f in &m.f { writeln!(s, "f {} {} {}", f[0] + 1, f[1] + 1, f[2] + 1).unwrap(); }
            s.into_bytes()
        }
        "stl" => {
            let mut b = vec![0u8; 80];
            b.extend((m.f.len() as u32).to_le_bytes());
            for f in &m.f {
                let [a, bb, c] = f.map(|i| m.v[i as usize]);
                let n = normal(a, bb, c);
                for x in [n, a, bb, c] { for k in x { b.extend(k.to_le_bytes()); } }
                b.extend([0, 0]);
            }
            b
        }
        "ply" => {
            let mut s = format!("ply\nformat ascii 1.0\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nelement face {}\nproperty list uchar int vertex_indices\nend_header\n", m.v.len(), m.f.len());
            for v in &m.v { writeln!(s, "{} {} {}", v[0], v[1], v[2]).unwrap(); }
            for f in &m.f { writeln!(s, "3 {} {} {}", f[0], f[1], f[2]).unwrap(); }
            s.into_bytes()
        }
        "glb" => write_glb(m),
        _ => return Err("Desteklenmeyen model".into()),
    };
    std::fs::write(p, bytes).map_err(|e| e.to_string())
}

fn normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    n.map(|x| x / l)
}

/// Çokgenleri üçgenlere böler (fan).
fn push_poly(m: &mut Mesh, idx: &[u32]) {
    for i in 1..idx.len().saturating_sub(1) { m.f.push([idx[0], idx[i], idx[i + 1]]); }
}

fn read_obj(s: &str) -> R<Mesh> {
    let mut m = Mesh::default();
    for line in s.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let c: Vec<f32> = it.take(3).filter_map(|x| x.parse().ok()).collect();
                if c.len() == 3 { m.v.push([c[0], c[1], c[2]]); }
            }
            Some("f") => {
                let n = m.v.len() as i64;
                let idx: Vec<u32> = it.filter_map(|t| t.split('/').next()?.parse::<i64>().ok())
                    .map(|i| if i < 0 { n + i } else { i - 1 })
                    .filter(|&i| i >= 0 && i < n).map(|i| i as u32).collect();
                push_poly(&mut m, &idx);
            }
            _ => {}
        }
    }
    Ok(m)
}

/// STL'deki tekrar eden köşeleri birleştirir (daha küçük ve düzgün OBJ/PLY için).
struct Dedup { map: HashMap<[u32; 3], u32> }
impl Dedup {
    fn id(&mut self, m: &mut Mesh, p: [f32; 3]) -> u32 {
        *self.map.entry(p.map(f32::to_bits)).or_insert_with(|| { m.v.push(p); m.v.len() as u32 - 1 })
    }
}

fn read_stl(d: &[u8]) -> R<Mesh> {
    let mut m = Mesh::default();
    let mut dd = Dedup { map: HashMap::new() };
    let binary = d.len() >= 84 && {
        let n = u32::from_le_bytes(d[80..84].try_into().unwrap()) as usize;
        d.len() == 84 + n * 50
    };
    if binary {
        for t in d[84..].chunks_exact(50) {
            let f = |o: usize| f32::from_le_bytes(t[o..o + 4].try_into().unwrap());
            let mut tri = [0u32; 3];
            for (k, base) in [12, 24, 36].into_iter().enumerate() {
                tri[k] = dd.id(&mut m, [f(base), f(base + 4), f(base + 8)]);
            }
            m.f.push(tri);
        }
    } else {
        let mut cur = Vec::new();
        for line in String::from_utf8_lossy(d).lines() {
            let mut it = line.split_whitespace();
            if it.next() == Some("vertex") {
                let c: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                if c.len() == 3 { cur.push(dd.id(&mut m, [c[0], c[1], c[2]])); }
                if cur.len() == 3 { m.f.push([cur[0], cur[1], cur[2]]); cur.clear(); }
            }
        }
    }
    Ok(m)
}

fn read_ply(d: &[u8]) -> R<Mesh> {
    let end = d.windows(10).position(|w| w == b"end_header").ok_or("PLY başlığı bozuk")?;
    let header = String::from_utf8_lossy(&d[..end]);
    let mut body = &d[end + 10..];
    while body.first().is_some_and(|c| *c == b'\r' || *c == b'\n') { body = &body[1..]; }
    let ascii = header.contains("format ascii");
    if !ascii && !header.contains("binary_little_endian") { return Err("Bu PLY türü desteklenmiyor".into()); }

    // elemanlar ve özellikleri
    struct El { name: String, count: usize, props: Vec<(String, String, Option<(String, String)>)> }
    let mut els: Vec<El> = Vec::new();
    for l in header.lines() {
        let t: Vec<&str> = l.split_whitespace().collect();
        match t.as_slice() {
            ["element", n, c] => els.push(El { name: n.to_string(), count: c.parse().unwrap_or(0), props: vec![] }),
            ["property", "list", ct, it, name] => if let Some(e) = els.last_mut() {
                e.props.push((name.to_string(), String::new(), Some((ct.to_string(), it.to_string()))));
            },
            ["property", ty, name] => if let Some(e) = els.last_mut() {
                e.props.push((name.to_string(), ty.to_string(), None));
            },
            _ => {}
        }
    }
    let size = |t: &str| match t { "char" | "uchar" | "int8" | "uint8" => 1, "short" | "ushort" | "int16" | "uint16" => 2, "double" | "float64" => 8, _ => 4 };
    let rd = |b: &[u8], t: &str| -> f64 {
        match t {
            "char" | "int8" => b[0] as i8 as f64, "uchar" | "uint8" => b[0] as f64,
            "short" | "int16" => i16::from_le_bytes([b[0], b[1]]) as f64,
            "ushort" | "uint16" => u16::from_le_bytes([b[0], b[1]]) as f64,
            "int" | "int32" => i32::from_le_bytes(b[..4].try_into().unwrap()) as f64,
            "uint" | "uint32" => u32::from_le_bytes(b[..4].try_into().unwrap()) as f64,
            "double" | "float64" => f64::from_le_bytes(b[..8].try_into().unwrap()),
            _ => f32::from_le_bytes(b[..4].try_into().unwrap()) as f64,
        }
    };

    let mut m = Mesh::default();
    let text = String::from_utf8_lossy(body);
    let mut toks = text.split_whitespace();
    let mut pos = 0usize;
    let mut next = |ty: &str| -> R<f64> {
        if ascii { toks.next().and_then(|x| x.parse().ok()).ok_or_else(|| "PLY verisi eksik".to_string()) }
        else {
            let n = size(ty);
            let b = body.get(pos..pos + n).ok_or("PLY verisi eksik")?;
            pos += n; Ok(rd(b, ty))
        }
    };
    for el in &els {
        for _ in 0..el.count {
            let mut xyz = [0f32; 3];
            for (name, ty, list) in &el.props {
                if let Some((ct, it)) = list {
                    let n = next(ct)? as usize;
                    let idx: Vec<u32> = (0..n).map(|_| next(it).map(|x| x as u32)).collect::<R<_>>()?;
                    if el.name == "face" { push_poly(&mut m, &idx); }
                } else {
                    let val = next(ty)? as f32;
                    match name.as_str() { "x" => xyz[0] = val, "y" => xyz[1] = val, "z" => xyz[2] = val, _ => {} }
                }
            }
            if el.name == "vertex" { m.v.push(xyz); }
        }
    }
    let n = m.v.len() as u32;
    m.f.retain(|f| f.iter().all(|&i| i < n));
    Ok(m)
}

fn read_gltf(p: &Path) -> R<Mesh> {
    let (doc, buffers, _) = gltf::import(p).map_err(|e| e.to_string())?;
    let mut m = Mesh::default();
    // sahnedeki düğümleri dünya dönüşümüyle birlikte birleştir
    fn walk(n: gltf::Node, parent: [[f32; 4]; 4], m: &mut Mesh, bufs: &[gltf::buffer::Data]) {
        let l = n.transform().matrix();
        let mut w = [[0f32; 4]; 4];
        for (c, col) in w.iter_mut().enumerate() { for (r, v) in col.iter_mut().enumerate() { *v = (0..4).map(|k| parent[k][r] * l[c][k]).sum(); } }
        if let Some(mesh) = n.mesh() {
            for prim in mesh.primitives() {
                let rd = prim.reader(|b| Some(&bufs[b.index()]));
                let Some(pos) = rd.read_positions() else { continue };
                let base = m.v.len() as u32;
                for q in pos { m.v.push([0, 1, 2].map(|r| w[0][r] * q[0] + w[1][r] * q[1] + w[2][r] * q[2] + w[3][r])); }
                let cnt = m.v.len() as u32 - base;
                let idx: Vec<u32> = match rd.read_indices() { Some(i) => i.into_u32().collect(), None => (0..cnt).collect() };
                for t in idx.chunks_exact(3) { m.f.push([base + t[0], base + t[1], base + t[2]]); }
            }
        }
        for c in n.children() { walk(c, w, m, bufs); }
    }
    let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let scene = doc.default_scene().or_else(|| doc.scenes().next()).ok_or("Sahne yok")?;
    for n in scene.nodes() { walk(n, id, &mut m, &buffers); }
    Ok(m)
}

fn write_glb(m: &Mesh) -> Vec<u8> {
    let mut bin = Vec::new();
    let (mut mn, mut mx) = ([f32::MAX; 3], [f32::MIN; 3]);
    for v in &m.v { for k in 0..3 { mn[k] = mn[k].min(v[k]); mx[k] = mx[k].max(v[k]); bin.extend(v[k].to_le_bytes()); } }
    let vlen = bin.len();
    for f in &m.f { for i in f { bin.extend(i.to_le_bytes()); } }
    let ilen = bin.len() - vlen;
    while bin.len() % 4 != 0 { bin.push(0); }
    let json = format!(r#"{{"asset":{{"version":"2.0","generator":"Morph"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"indices":1}}]}}],"buffers":[{{"byteLength":{}}}],"bufferViews":[{{"buffer":0,"byteLength":{vlen},"target":34962}},{{"buffer":0,"byteOffset":{vlen},"byteLength":{ilen},"target":34963}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":{},"type":"VEC3","min":[{},{},{}],"max":[{},{},{}]}},{{"bufferView":1,"componentType":5125,"count":{},"type":"SCALAR"}}]}}"#,
        bin.len(), m.v.len(), mn[0], mn[1], mn[2], mx[0], mx[1], mx[2], m.f.len() * 3);
    let mut j = json.into_bytes();
    while j.len() % 4 != 0 { j.push(b' '); }
    let mut out = Vec::new();
    out.extend(b"glTF"); out.extend(2u32.to_le_bytes()); out.extend(((12 + 8 + j.len() + 8 + bin.len()) as u32).to_le_bytes());
    out.extend((j.len() as u32).to_le_bytes()); out.extend(b"JSON"); out.extend(j);
    out.extend((bin.len() as u32).to_le_bytes()); out.extend(b"BIN\0"); out.extend(bin);
    out
}

/// Binary FBX (7.x): tüm Geometry düğümlerinin köşe ve yüzlerini birleştirir.
/// Şimdilik sadece şekil: doku, animasyon ve kemik aktarılmaz.
fn read_fbx(p: &Path) -> R<Mesh> {
    use fbxcel::low::v7400::AttributeValue as A;
    use fbxcel::tree::any::AnyTree;
    let f = std::io::BufReader::new(std::fs::File::open(p).map_err(|e| e.to_string())?);
    let tree = match AnyTree::from_seekable_reader(f) {
        Ok(AnyTree::V7400(_, t, _)) => t,
        Ok(_) => return Err("Bu FBX sürümü desteklenmiyor".into()),
        Err(_) => return Err(crate::t("Sadece binary FBX destekleniyor (ASCII FBX değil)", "Only binary FBX is supported (not ASCII FBX)")),
    };
    let mut m = Mesh::default();
    let objects = tree.root().first_child_by_name("Objects").ok_or("FBX: Objects yok")?;
    for g in objects.children_by_name("Geometry") {
        let verts: Vec<f64> = match g.first_child_by_name("Vertices").and_then(|n| n.attributes().first().cloned()) {
            Some(A::ArrF64(v)) => v,
            Some(A::ArrF32(v)) => v.into_iter().map(f64::from).collect(),
            _ => continue,
        };
        let idx: Vec<i32> = match g.first_child_by_name("PolygonVertexIndex").and_then(|n| n.attributes().first().cloned()) {
            Some(A::ArrI32(v)) => v,
            _ => continue,
        };
        let base = m.v.len() as u32;
        let n = (verts.len() / 3) as u32;
        for c in verts.chunks_exact(3) { m.v.push([c[0] as f32, c[1] as f32, c[2] as f32]); }
        let mut poly = Vec::new();
        for i in idx {
            let (v, end) = if i < 0 { ((!i) as u32, true) } else { (i as u32, false) };
            if v < n { poly.push(base + v); }
            if end { push_poly(&mut m, &poly); poly.clear(); }
        }
    }
    Ok(m)
}

//! Veri dosyaları: JSON, YAML, TOML, CSV birbirine.

use crate::{e, t, Result};
use serde_json::{Map, Value};
use std::path::Path;

fn read(p: &Path) -> Result<Value> {
    let s = std::fs::read_to_string(p).map_err(e)?;
    Ok(match crate::real_ext(p).as_str() {
        "json" => serde_json::from_str(&s).map_err(e)?,
        "yaml" | "yml" => serde_yaml::from_str(&s).map_err(e)?,
        "toml" => toml::from_str::<toml::Value>(&s).map_err(e).and_then(|v| serde_json::to_value(v).map_err(e))?,
        "csv" => {
            // ilk satır başlık; sayılar sayı olarak okunur
            let mut rd = csv::Reader::from_reader(s.as_bytes());
            let heads = rd.headers().map_err(e)?.clone();
            let mut rows = Vec::new();
            for rec in rd.records() {
                let rec = rec.map_err(e)?;
                let mut m = Map::new();
                for (h, v) in heads.iter().zip(rec.iter()) {
                    let val = v.parse::<i64>().map(Value::from).or_else(|_| v.parse::<f64>().map(Value::from))
                        .unwrap_or_else(|_| match v { "true" => Value::Bool(true), "false" => Value::Bool(false), _ => Value::from(v) });
                    m.insert(h.to_string(), val);
                }
                rows.push(Value::Object(m));
            }
            Value::Array(rows)
        }
        _ => return Err("format".into()),
    })
}

fn cell(v: &Value) -> String {
    match v { Value::String(s) => s.clone(), Value::Null => String::new(), x => x.to_string() }
}

pub fn convert(src: &Path, out: &Path, to: &str) -> Result<()> {
    let v = read(src)?;
    let text = match to {
        "json" => serde_json::to_string_pretty(&v).map_err(e)?,
        "yaml" => serde_yaml::to_string(&v).map_err(e)?,
        "toml" => {
            let v = if v.is_object() { v } else { serde_json::json!({ "kayit": v }) }; // TOML kökü tablo olmalı
            toml::to_string_pretty(&v).map_err(e)?
        }
        "csv" => {
            // TOML'dan gelen {"kayit": [...]} sarmalını aç
            let v = match &v { Value::Object(m) if m.len() == 1 && m.values().next().is_some_and(Value::is_array) => m.values().next().unwrap().clone(), _ => v };
            let rows = match &v { Value::Array(a) => a.clone(), Value::Object(_) => vec![v.clone()], _ => vec![] };
            let mut heads: Vec<String> = Vec::new();
            for r in &rows { if let Value::Object(m) = r { for k in m.keys() { if !heads.contains(k) { heads.push(k.clone()); } } } }
            if heads.is_empty() { return Err(t("CSV için tablo şeklinde veri gerekli", "CSV needs table-like data")); }
            let mut w = csv::Writer::from_writer(Vec::new());
            w.write_record(&heads).map_err(e)?;
            for r in &rows { w.write_record(heads.iter().map(|h| r.get(h).map(cell).unwrap_or_default())).map_err(e)?; }
            String::from_utf8(w.into_inner().map_err(e)?).map_err(e)?
        }
        _ => return Err("format".into()),
    };
    std::fs::write(out, text).map_err(e)
}

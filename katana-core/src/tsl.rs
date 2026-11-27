//! BOSS TONE STUDIO liveset files (`.tsl`).
//!
//! A liveset is JSON (BTS `liveset_converter.js`, `librarian_services.js`):
//!
//! ```json
//! { "name": "My set", "formatRev": "0002", "device": "KATANA MkII",
//!   "data": [[ { "memo": {…}, "paramSet": {
//!       "UserPatch%PatchName": ["4B", "41", …],
//!       "UserPatch%Patch_0":   ["00", "0A", …], … } }, … ]] }
//! ```
//!
//! Each patch's `paramSet` maps BTS block ids to the block's bytes as hex
//! strings: exactly the blocks of [`crate::mk2::PATCH`]. Blocks a file lacks
//! (older format revisions predate BTS 2.0's blocks) get BTS's initial values.
//! Livesets for other models (`"device": "KATANA"` is the MkI) are refused.

use serde_json::{Map, Value as Json, json};
use serde_norway::Value;
use thiserror::Error;

use crate::codec::CodecError;
use crate::device::{Target, canonical};
use crate::mk2;

/// The `device` string of a KATANA MkII liveset (BTS `ProductSetting.name`).
pub const TSL_DEVICE: &str = "KATANA MkII";
/// The format revision BTS 2.1 writes.
pub const TSL_FORMAT_REV: &str = "0002";

#[derive(Debug, Error)]
pub enum TslError {
    #[error("not a liveset file: {0}")]
    Json(String),
    #[error("liveset is for {0:?}, not a KATANA MkII")]
    WrongDevice(String),
    #[error("patch {index}: {reason}")]
    Patch { index: usize, reason: String },
}

/// One patch of a liveset.
#[derive(Debug, Clone, PartialEq)]
pub struct TslPatch {
    /// The patch document (as `katana dump edit` writes it).
    pub patch: Value,
    /// BTS's memo (free-form JSON), kept as text.
    pub memo: Option<String>,
}

/// A liveset: its name and patches.
#[derive(Debug, Clone, PartialEq)]
pub struct Liveset {
    pub name: String,
    pub patches: Vec<TslPatch>,
}

fn block_bytes(v: &Json, len: usize) -> Option<Vec<u8>> {
    let a = v.as_array()?;
    if a.len() != len {
        return None;
    }
    a.iter()
        .map(|x| match x {
            Json::String(s) => u8::from_str_radix(s.trim(), 16).ok(),
            Json::Number(n) => n.as_u64().and_then(|n| u8::try_from(n).ok()),
            _ => None,
        })
        .map(|b| b.filter(|&b| b < 0x80))
        .collect()
}

/// Parse a `.tsl` file.
pub fn parse(text: &str) -> Result<Liveset, TslError> {
    let root: Json = serde_json::from_str(text).map_err(|e| TslError::Json(e.to_string()))?;
    let device = root["device"].as_str().unwrap_or_default();
    if device != TSL_DEVICE {
        return Err(TslError::WrongDevice(device.to_string()));
    }
    let patches = root["data"]
        .get(0)
        .and_then(Json::as_array)
        .ok_or_else(|| TslError::Json("no `data[0]` patch list".into()))?;
    let init = init_blocks();
    let mut out = Vec::with_capacity(patches.len());
    for (index, p) in patches.iter().enumerate() {
        let err = |reason: String| TslError::Patch { index, reason };
        let set = p["paramSet"]
            .as_object()
            .ok_or_else(|| err("no paramSet".into()))?;
        let mut blocks = init.clone();
        for (i, b) in mk2::PATCH.blocks.iter().enumerate() {
            if let Some(v) = set.get(&format!("UserPatch%{}", b.name)) {
                blocks[i] = block_bytes(v, b.len())
                    .ok_or_else(|| err(format!("block {} is not {} hex bytes", b.name, b.len())))?;
            }
        }
        let doc = mk2::PATCH
            .decode(|i, _| Ok(&blocks[i][..]))
            .map_err(|e: CodecError| err(e.to_string()))?;
        let patch = canonical(Target::Edit, &doc).map_err(err)?;
        let memo = p.get("memo").filter(|m| !m.is_null()).map(Json::to_string);
        out.push(TslPatch { patch, memo });
    }
    Ok(Liveset {
        name: root["name"].as_str().unwrap_or_default().to_string(),
        patches: out,
    })
}

/// BTS's initial bytes of every patch block.
fn init_blocks() -> Vec<Vec<u8>> {
    use midi_access_core::Device;
    let doc = crate::Katana::defaults("edit").expect("edit defaults");
    mk2::PATCH
        .encode(&doc)
        .expect("defaults encode")
        .into_iter()
        .map(|(_, d)| d)
        .collect()
}

/// Write patch documents as a `.tsl` liveset BTS can import.
pub fn write(name: &str, patches: &[Value]) -> Result<String, TslError> {
    let mut data = Vec::with_capacity(patches.len());
    for (index, p) in patches.iter().enumerate() {
        let err = |reason: String| TslError::Patch { index, reason };
        let v = canonical(Target::Edit, p).map_err(err)?;
        let blocks = mk2::PATCH.encode(&v).map_err(|e| err(e.to_string()))?;
        let mut set = Map::new();
        for (b, bytes) in blocks {
            let hex: Vec<Json> = bytes
                .iter()
                .map(|x| Json::String(format!("{x:02X}")))
                .collect();
            set.insert(format!("UserPatch%{}", b.name), Json::Array(hex));
        }
        data.push(json!({ "memo": null, "paramSet": set }));
    }
    let root = json!({
        "name": name,
        "formatRev": TSL_FORMAT_REV,
        "device": TSL_DEVICE,
        "data": [data],
    });
    serde_json::to_string_pretty(&root).map_err(|e| TslError::Json(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use midi_access_core::Device;

    #[test]
    fn write_then_parse_round_trips() {
        let mut a = crate::Katana::defaults("edit").unwrap();
        a["name"] = Value::String("CRUNCHY".into());
        a["booster"]["drive"] = Value::Number(88.into());
        let b = crate::Katana::defaults("edit").unwrap();
        let text = write("Test set", &[a.clone(), b.clone()]).unwrap();
        let set = parse(&text).unwrap();
        assert_eq!(set.name, "Test set");
        assert_eq!(set.patches.len(), 2);
        assert_eq!(set.patches[0].patch, a);
        assert_eq!(set.patches[1].patch, b);
    }

    #[test]
    fn missing_blocks_get_initial_values_and_lowercase_hex_is_fine() {
        let text = r#"{"name":"old","formatRev":"0001","device":"KATANA MkII","data":[[
            {"memo":{"note":"x"},"paramSet":{
              "UserPatch%PatchName":["4f","4c","44","20","20","20","20","20","20","20","20","20","20","20","20","20"]}}]]}"#;
        let set = parse(text).unwrap();
        let p = &set.patches[0];
        assert_eq!(p.patch["name"].as_str(), Some("OLD"));
        assert_eq!(p.memo.as_deref(), Some(r#"{"note":"x"}"#));
        assert_eq!(
            p.patch["booster"],
            crate::Katana::defaults("edit").unwrap()["booster"]
        );
    }

    #[test]
    fn refuses_other_devices_and_bad_blocks() {
        let mk1 = r#"{"name":"x","formatRev":"0001","device":"KATANA","data":[[]]}"#;
        assert!(matches!(parse(mk1), Err(TslError::WrongDevice(d)) if d == "KATANA"));
        let short = r#"{"name":"x","device":"KATANA MkII","data":[[{"paramSet":{"UserPatch%PatchName":["41"]}}]]}"#;
        assert!(matches!(
            parse(short),
            Err(TslError::Patch { index: 0, .. })
        ));
        assert!(matches!(parse("nope"), Err(TslError::Json(_))));
    }
}

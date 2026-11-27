//! Table-driven parameter codec.
//!
//! Every KATANA parameter is one generated [`P`] in a [`Layout`] (offset, wire
//! encoding, display offset, range), and one [`Bind`] that puts it at a path
//! of the area's document. Decoding walks the bindings and builds a
//! `serde_norway::Value`; encoding walks them again and writes each value back.
//! The generated document types ([`crate::mk2::doc`]) only check a document's
//! shape: offsets, ranges and names all come from the tables, never from
//! hand-written code.
//!
//! ## Encodings (BTS `constant.js`)
//!
//! | [`Enc`] | Bytes | Raw value |
//! |---|---|---|
//! | `I7`  | 1 | the byte |
//! | `I14` | 2 | `(a<<7)\|b` |
//! | `N2`  | 2 | nibbles, high first |
//! | `N4`  | 4 | nibbles, high first |
//! | `Text(n)` | n | ASCII, space padded |
//!
//! Displayed value = raw − `ofs` (BTS's `ofs`): `ofs: 50` stores −50…+50 as
//! 0…100, `ofs: -1` stores a 1-based value 0-based.
//!
//! Bytes no binding covers (padding, and parameters BTS leaves unnamed) are
//! kept per block in the document's `reserved` section as hex, so a dump
//! re-encodes byte-exact. A document without them gets BTS's initial values.

use serde_norway::{Mapping, Value};

pub use midi_access_core::codec::CodecError;

/// Wire encoding of one parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enc {
    I7,
    I14,
    N2,
    N4,
    Text(usize),
}

impl Enc {
    /// Width in bytes.
    pub const fn width(self) -> usize {
        match self {
            Enc::I7 => 1,
            Enc::I14 | Enc::N2 => 2,
            Enc::N4 => 4,
            Enc::Text(n) => n,
        }
    }
}

/// One parameter of a layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P {
    /// BTS's parameter id (`PRM_…`); empty for parameters BTS leaves unnamed.
    pub id: &'static str,
    /// BTS's display name.
    pub name: &'static str,
    /// Byte offset inside the block.
    pub off: usize,
    pub enc: Enc,
    /// Display offset: `display = raw - ofs`.
    pub ofs: i64,
    /// Display range, inclusive.
    pub min: i64,
    pub max: i64,
    /// BTS's initial display value.
    pub init: i64,
}

impl P {
    /// Raw (stored) value from a block's bytes.
    pub fn read_raw(&self, block: &[u8]) -> i64 {
        let b = &block[self.off..self.off + self.enc.width()];
        match self.enc {
            Enc::I7 => b[0] as i64,
            Enc::I14 => ((b[0] as i64) << 7) | b[1] as i64,
            Enc::N2 | Enc::N4 => b.iter().fold(0i64, |a, &x| (a << 4) | (x & 0x0F) as i64),
            Enc::Text(_) => 0,
        }
    }

    /// Display value from data that starts at this parameter (a
    /// single-parameter DT1's payload).
    pub fn display_from_data(&self, data: &[u8]) -> Option<i64> {
        let w = self.enc.width();
        if data.len() < w || matches!(self.enc, Enc::Text(_)) {
            return None;
        }
        let mut buf = vec![0u8; self.off + w];
        buf[self.off..].copy_from_slice(&data[..w]);
        Some(self.read_raw(&buf) - self.ofs)
    }

    fn write_raw(&self, out: &mut [u8], raw: i64) {
        let w = self.enc.width();
        let b = &mut out[self.off..self.off + w];
        match self.enc {
            Enc::I7 => b[0] = (raw & 0x7F) as u8,
            Enc::I14 => {
                b[0] = ((raw >> 7) & 0x7F) as u8;
                b[1] = (raw & 0x7F) as u8;
            }
            Enc::N2 | Enc::N4 => {
                for (i, x) in b.iter_mut().enumerate() {
                    *x = ((raw >> (4 * (w - 1 - i))) & 0x0F) as u8;
                }
            }
            Enc::Text(_) => {}
        }
    }

    fn range_err(&self, field: &str, value: i64) -> CodecError {
        CodecError::OutOfRange {
            field: leak(field),
            value: value as i32,
            valid: leak(&format!("{}..={}", self.min, self.max)),
        }
    }

    /// Decode and range-check the display value.
    pub fn decode(&self, block: &[u8], field: &str) -> Result<i64, CodecError> {
        let v = self.read_raw(block) - self.ofs;
        if (self.min..=self.max).contains(&v) {
            Ok(v)
        } else {
            Err(self.range_err(field, v))
        }
    }

    /// Range-check and encode a display value.
    pub fn encode(&self, out: &mut [u8], v: i64, field: &str) -> Result<(), CodecError> {
        if !(self.min..=self.max).contains(&v) {
            return Err(self.range_err(field, v));
        }
        self.write_raw(out, v + self.ofs);
        Ok(())
    }
}

/// `CodecError` wants `&'static str`s; errors are rare, so leak them.
fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

/// A parameter table shared by every block with the same shape (MOD and FX,
/// DELAY 1 and 2, the three tone shapes …).
#[derive(Debug)]
pub struct Layout {
    /// BTS's table name, e.g. `prm_prop_patch_fx`.
    pub name: &'static str,
    /// Length in bytes, padding included.
    pub len: usize,
    pub params: &'static [P],
}

/// One leaf block of an area.
#[derive(Debug)]
pub struct Block {
    /// BTS's block name, e.g. `Fx(1)`.
    pub name: &'static str,
    /// Snake-case key, used under `reserved`.
    pub key: &'static str,
    /// Wire address (four 7-bit bytes in a `u32`): absolute for the system and
    /// setup areas, an offset from the patch base for patches.
    pub addr: u32,
    pub layout: &'static Layout,
    /// Offsets of the bytes no binding covers.
    pub reserved: &'static [usize],
    /// BTS's initial values of those bytes (padding is zero).
    pub reserved_init: &'static [u8],
    /// Byte ranges the amp keeps for itself, as `(offset, fill)`: left out of
    /// the document and never written; `fill` stands in for them where a whole
    /// block is needed (a liveset export).
    pub owned: &'static [(usize, &'static [u8])],
}

impl Block {
    /// The parts of the block that are written: `(offset, length)` runs
    /// around the [`owned`](Self::owned) ranges.
    pub fn written_runs(&self) -> Vec<(usize, usize)> {
        let mut runs = Vec::new();
        let mut at = 0;
        let mut owned: Vec<_> = self.owned.iter().map(|(o, f)| (*o, f.len())).collect();
        owned.sort();
        for (o, n) in owned {
            if o > at {
                runs.push((at, o - at));
            }
            at = at.max(o + n);
        }
        if at < self.len() {
            runs.push((at, self.len() - at));
        }
        runs
    }

    pub fn len(&self) -> usize {
        self.layout.len
    }

    pub fn is_empty(&self) -> bool {
        self.layout.len == 0
    }

    /// The block's wire address as four bytes.
    pub fn address(&self) -> [u8; 4] {
        self.addr.to_be_bytes()
    }

    /// The block's absolute address under `base` (a patch base, or zero).
    pub fn at(&self, base: [u8; 4]) -> [u8; 4] {
        crate::address::add_offset(base, self.address())
    }

    fn check(&self, bytes: &[u8]) -> Result<(), CodecError> {
        if bytes.len() == self.len() {
            Ok(())
        } else {
            Err(CodecError::WrongLength {
                expected: self.len(),
                actual: bytes.len(),
            })
        }
    }
}

/// The Rust type of a document field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Bool,
    U8,
    I8,
    U16,
    I16,
    Text,
}

/// Where one named parameter lives in an area's document.
#[derive(Debug)]
pub struct Bind {
    /// Dotted serde path inside the area document, e.g. `mod.chorus.low_rate`.
    pub path: &'static str,
    /// Index into the area's block table.
    pub block: usize,
    /// Index into the block layout's `params`.
    pub param: usize,
    pub ty: Ty,
    /// Value catalog naming the stored values, if any.
    pub catalog: Option<&'static str>,
    /// Display unit, if BTS shows one.
    pub unit: Option<&'static str>,
    /// Spoken label (from BTS's display name).
    pub label: &'static str,
    /// Display group, e.g. `MOD Chorus`.
    pub group: &'static str,
}

/// A value catalog: stored display value → name.
#[derive(Debug)]
pub struct Catalog {
    pub name: &'static str,
    pub entries: &'static [(i64, &'static str)],
}

/// An area's tables: its blocks and the bindings of its named parameters.
#[derive(Debug, Clone, Copy)]
pub struct AreaMap {
    pub blocks: &'static [Block],
    pub binds: &'static [Bind],
}

impl AreaMap {
    /// The layout parameter a binding refers to.
    pub fn param(&self, b: &Bind) -> &'static P {
        &self.blocks[b.block].layout.params[b.param]
    }

    /// Decode an area from a lookup that returns the bytes of block `i`.
    ///
    /// A block's `reserved` bytes that equal BTS's initial values decode to an
    /// empty string (which encodes back to the same bytes).
    pub fn decode<'a>(
        &self,
        get: impl Fn(usize, &Block) -> Result<&'a [u8], CodecError>,
    ) -> Result<Value, CodecError> {
        let mut data = Vec::with_capacity(self.blocks.len());
        for (i, b) in self.blocks.iter().enumerate() {
            let d = get(i, b)?;
            b.check(d)?;
            data.push(d);
        }
        let mut root = Mapping::new();
        for b in self.binds {
            let p = self.param(b);
            let bytes = data[b.block];
            let v = match b.ty {
                Ty::Text => {
                    let s = &bytes[p.off..p.off + p.enc.width()];
                    if s.iter().any(|&c| c >= 0x80) {
                        return Err(CodecError::BadString {
                            field: leak(b.path),
                            reason: "byte above 0x7F",
                        });
                    }
                    Value::String(String::from_utf8_lossy(s).trim_end().to_string())
                }
                Ty::Bool => match p.decode(bytes, b.path)? {
                    0 => Value::Bool(false),
                    1 => Value::Bool(true),
                    v => return Err(p.range_err(b.path, v)),
                },
                _ => Value::Number(p.decode(bytes, b.path)?.into()),
            };
            insert(&mut root, b.path, v);
        }
        let mut reserved = Mapping::new();
        for (b, d) in self.blocks.iter().zip(&data) {
            if !b.reserved.is_empty() {
                let raw: Vec<u8> = b.reserved.iter().map(|&o| d[o]).collect();
                let hex = if raw == b.reserved_init {
                    String::new()
                } else {
                    to_hex(&raw)
                };
                reserved.insert(Value::String(b.key.into()), Value::String(hex));
            }
        }
        root.insert(Value::String("reserved".into()), Value::Mapping(reserved));
        Ok(Value::Mapping(root))
    }

    /// Encode a (complete) area document to `(block, bytes)` pairs, in
    /// address order.
    pub fn encode(&self, doc: &Value) -> Result<Vec<(&'static Block, Vec<u8>)>, CodecError> {
        let mut out: Vec<Vec<u8>> = self
            .blocks
            .iter()
            .map(|b| {
                let mut v = vec![0u8; b.len()];
                for (&o, &x) in b.reserved.iter().zip(b.reserved_init) {
                    v[o] = x;
                }
                for (o, fill) in b.owned {
                    v[*o..*o + fill.len()].copy_from_slice(fill);
                }
                v
            })
            .collect();
        for b in self.binds {
            let p = self.param(b);
            let v = lookup(doc, b.path).ok_or_else(|| missing(b.path))?;
            let buf = &mut out[b.block];
            match b.ty {
                Ty::Text => {
                    let s = v.as_str().ok_or_else(|| missing(b.path))?;
                    let n = p.enc.width();
                    if s.len() > n {
                        return Err(CodecError::BadString {
                            field: leak(b.path),
                            reason: "too long",
                        });
                    }
                    if s.bytes().any(|c| !(0x20..0x7F).contains(&c)) {
                        return Err(CodecError::BadString {
                            field: leak(b.path),
                            reason: "only printable ASCII is allowed",
                        });
                    }
                    let mut t = s.as_bytes().to_vec();
                    t.resize(n, b' ');
                    buf[p.off..p.off + n].copy_from_slice(&t);
                }
                Ty::Bool => {
                    let x = v.as_bool().ok_or_else(|| missing(b.path))?;
                    p.encode(buf, x as i64, b.path)?;
                }
                _ => {
                    let x = v.as_i64().ok_or_else(|| missing(b.path))?;
                    p.encode(buf, x, b.path)?;
                }
            }
        }
        if let Some(Value::Mapping(res)) = lookup(doc, "reserved") {
            for (b, buf) in self.blocks.iter().zip(out.iter_mut()) {
                let Some(hex) = res.get(b.key).and_then(Value::as_str) else {
                    continue;
                };
                if hex.trim().is_empty() {
                    continue;
                }
                let raw = from_hex(hex).ok_or_else(|| bad_reserved(b.key))?;
                if raw.len() != b.reserved.len() || raw.iter().any(|&x| x >= 0x80) {
                    return Err(bad_reserved(b.key));
                }
                for (&o, &x) in b.reserved.iter().zip(&raw) {
                    buf[o] = x;
                }
            }
        }
        Ok(self.blocks.iter().zip(out).collect())
    }

    /// The binding (and its parameter) at byte `off` of block `block`.
    pub fn bind_at(&self, block: usize, off: usize) -> Option<(&'static Bind, &'static P)> {
        self.binds.iter().find_map(|b| {
            let p = self.param(b);
            (b.block == block && p.off == off).then_some((b, p))
        })
    }
}

fn missing(path: &str) -> CodecError {
    CodecError::Yaml(format!("missing or mistyped field `{path}`"))
}

fn bad_reserved(key: &str) -> CodecError {
    CodecError::Yaml(format!(
        "reserved.{key}: expected the block's hex bytes (or an empty string)"
    ))
}

/// Insert `v` at dotted `path`, creating mappings on the way.
fn insert(root: &mut Mapping, path: &str, v: Value) {
    let (head, rest) = match path.split_once('.') {
        Some((h, r)) => (h, Some(r)),
        None => (path, None),
    };
    let key = Value::String(head.into());
    match rest {
        None => {
            root.insert(key, v);
        }
        Some(rest) => {
            if !matches!(root.get(&key), Some(Value::Mapping(_))) {
                root.insert(key.clone(), Value::Mapping(Mapping::new()));
            }
            if let Some(Value::Mapping(m)) = root.get_mut(&key) {
                insert(m, rest, v);
            }
        }
    }
}

/// The value at dotted `path`.
pub fn lookup<'a>(doc: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(doc, |v, k| v.get(k))
}

/// Bytes as space-separated upper-case hex.
pub fn to_hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parse hex bytes, ignoring whitespace.
pub fn from_hex(s: &str) -> Option<Vec<u8>> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mk2::map::layout;

    fn find(l: &Layout, id: &str) -> P {
        *l.params.iter().find(|p| p.id == id).unwrap()
    }

    #[test]
    fn encodings_and_offsets() {
        let l = &layout::PATCH_0;
        let tone = find(l, "PRM_ODDS_TONE"); // I7, ofs 50, -50..50
        let mut b = vec![0u8; l.len];
        tone.encode(&mut b, -50, "x").unwrap();
        assert_eq!(b[tone.off], 0);
        tone.encode(&mut b, 50, "x").unwrap();
        assert_eq!(b[tone.off], 100);
        assert!(tone.encode(&mut b, 51, "x").is_err());
        assert_eq!(tone.decode(&b, "x").unwrap(), 50);

        let d = &layout::PATCH_DELAY;
        let time = find(d, "PRM_DLY_COMMON_DLY_TIME"); // I14, 1..2000
        let mut b = vec![0u8; d.len];
        time.encode(&mut b, 2000, "x").unwrap();
        assert_eq!(&b[time.off..time.off + 2], &[0x0F, 0x50]);
        assert_eq!(time.decode(&b, "x").unwrap(), 2000);
        assert_eq!(time.display_from_data(&[0x03, 0x10]), Some(400));

        let r = &layout::PATCH_1;
        let rt = find(r, "PRM_REVERB_TIME"); // ofs -1: 1..100 stored 0..99
        let mut b = vec![0u8; r.len];
        rt.encode(&mut b, 1, "x").unwrap();
        assert_eq!(b[rt.off], 0);
    }

    #[test]
    fn hex() {
        assert_eq!(to_hex(&[0, 0x7F, 0x10]), "00 7F 10");
        assert_eq!(from_hex("00 7f\n10"), Some(vec![0, 0x7F, 0x10]));
        assert_eq!(from_hex("0"), None);
    }
}

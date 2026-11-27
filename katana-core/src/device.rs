//! [`Device`] implementation for the BOSS KATANA MkII: plugs the table-driven
//! codec into the generic CLI engine (`midi-access-cli`) and MCP server
//! (`midi-access-mcp`), with `serde_norway::Value` as the document format.
//!
//! ## Areas
//!
//! - `setup`  — the current channel, `00 01 00 00`.
//! - `system` — global settings, 13 blocks from `00 00 00 00`.
//! - `edit`   — the temporary patch (what the amp plays), `60 00 00 00`.
//! - `panel`, `a1` … `a4`, `b1` … `b4` — the stored patches, `10 0n 00 00`.
//!
//! Each block is requested with its own RQ1 and written with DT1s of at most
//! 128 bytes, as BTS does. Writing `edit` leaves out the panel status block
//! (knob positions and LEDs), as BTS does when it loads a patch into the
//! temporary patch. Stored patches are written whole, status included; the
//! PANEL memory is read-only here. `--store <A1…B4>` copies a patch document to
//! a channel, and `load <PANEL|A1…B4>` selects one.
//!
//! Nothing this module encodes addresses the `7F` command area.

use serde_norway::Value;

use midi_access_core::{Area, Catalogs, Device, DeviceError, Inbound, Params, split_sysex};

use crate::address::{
    AddressSpace, CMD_COMM_MODE, SETUP_BASE, Slot, TEMPORARY_BASE, from_u28, size_field, to_u28,
};
use crate::codec::{AreaMap, CodecError};
use crate::mk2::{self, PANEL_BLOCK, PATCH_WRITE_ORDER};
use crate::profile::ModelProfile;
use crate::sysex::{CMD_DT1, DEVICE_ID_DEFAULT, Frame, is_identity_reply};

/// The BOSS KATANA MkII.
pub struct Katana;

/// Largest RQ1/DT1 payload, as BTS splits them (`SYSEX_MAXLEN`).
pub const MAX_CHUNK: usize = 128;

/// Name of a patch created from scratch.
pub const INIT_PATCH_NAME: &str = "INIT PATCH";

const AREAS: &[Area] = &[
    Area {
        name: "setup",
        label: "Setup",
        about: "The current channel: PANEL, A CH1-4 or B CH1-4",
    },
    Area {
        name: "system",
        label: "System",
        about: "Global settings: USB, global EQ, tone shapes, line out, power, GA-FC, MIDI",
    },
    Area {
        name: "edit",
        label: "Patch",
        about: "The temporary patch: booster, amp, EQ, MOD, FX, delays, reverb, pedal FX, controls",
    },
    Area {
        name: "panel",
        label: "PANEL memory",
        about: "The stored PANEL patch (read-only)",
    },
    Area {
        name: "a1",
        label: "A: CH1",
        about: "Stored patch, bank A channel 1",
    },
    Area {
        name: "a2",
        label: "A: CH2",
        about: "Stored patch, bank A channel 2",
    },
    Area {
        name: "a3",
        label: "A: CH3",
        about: "Stored patch, bank A channel 3",
    },
    Area {
        name: "a4",
        label: "A: CH4",
        about: "Stored patch, bank A channel 4",
    },
    Area {
        name: "b1",
        label: "B: CH1",
        about: "Stored patch, bank B channel 1",
    },
    Area {
        name: "b2",
        label: "B: CH2",
        about: "Stored patch, bank B channel 2",
    },
    Area {
        name: "b3",
        label: "B: CH3",
        about: "Stored patch, bank B channel 3",
    },
    Area {
        name: "b4",
        label: "B: CH4",
        about: "Stored patch, bank B channel 4",
    },
];

/// What an area name refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Setup,
    System,
    /// The temporary patch.
    Edit,
    /// A stored patch.
    Stored(Slot),
}

impl Target {
    pub fn parse(area: &str) -> Option<Self> {
        Some(match area {
            "setup" => Target::Setup,
            "system" => Target::System,
            "edit" => Target::Edit,
            other => Target::Stored(Slot::parse(other).filter(|s| s.area() == other)?),
        })
    }

    fn map(self) -> AreaMap {
        match self {
            Target::Setup => mk2::SETUP,
            Target::System => mk2::SYSTEM,
            Target::Edit | Target::Stored(_) => mk2::PATCH,
        }
    }

    /// Base address the area's block addresses are relative to.
    fn base(self) -> [u8; 4] {
        match self {
            Target::Setup | Target::System => [0, 0, 0, 0],
            Target::Edit => TEMPORARY_BASE,
            Target::Stored(s) => s.base(),
        }
    }
}

/// Wire device ID: the engine's `--device` number as is. Its default, 0, is
/// the `00` a stock KATANA answers on ([`DEVICE_ID_DEFAULT`]).
fn device_id(ch: u8) -> u8 {
    ch
}

fn dec(e: impl std::fmt::Display) -> DeviceError {
    DeviceError::Decode(e.to_string())
}
fn enc(e: impl std::fmt::Display) -> DeviceError {
    DeviceError::Encode(e.to_string())
}
fn unknown(area: &str) -> DeviceError {
    DeviceError::UnknownArea(area.to_string())
}

/// RQ1 frames reading `len` bytes at `address`, split into [`MAX_CHUNK`] pieces.
pub fn request_frames(id: u8, address: [u8; 4], len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut a = to_u28(address);
    let mut left = len;
    while left > 0 {
        let n = left.min(MAX_CHUNK);
        out.extend(Frame::data_request(id, from_u28(a), size_field(n)).encode());
        a += n as u32;
        left -= n;
    }
    out
}

/// DT1 frames writing `data` at `address`, split into [`MAX_CHUNK`] pieces.
pub fn data_set_frames(id: u8, address: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut a = to_u28(address);
    for chunk in data.chunks(MAX_CHUNK) {
        out.extend(Frame::data_set(id, from_u28(a), chunk.to_vec()).encode());
        a += chunk.len() as u32;
    }
    out
}

/// Every DT1 in a collected dump.
pub fn dt1_frames(dump: &[u8]) -> Vec<Frame> {
    split_sysex(dump)
        .into_iter()
        .filter_map(|f| Frame::decode(&f).ok())
        .filter(|f| f.command == CMD_DT1)
        .collect()
}

/// Reassemble `len` bytes starting at `base` from DT1 frames that together
/// cover the range. A frame may start before the range: on a channel change
/// the amp pushes the whole patch as 241-byte DT1s that ignore block
/// boundaries. Later frames win where frames overlap.
pub fn collect(frames: &[Frame], base: [u8; 4], len: usize) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::with_capacity(len);
    let mut a = to_u28(base);
    while out.len() < len {
        let hit = frames.iter().rev().find_map(|f| {
            let start = to_u28(f.address);
            let skip = a.checked_sub(start)? as usize;
            (skip < f.data.len()).then(|| &f.data[skip..])
        });
        match hit {
            Some(d) => {
                out.extend_from_slice(d);
                a += d.len() as u32;
            }
            None => break,
        }
    }
    if out.len() < len {
        return Err(CodecError::WrongLength {
            expected: len,
            actual: out.len(),
        });
    }
    out.truncate(len);
    Ok(out)
}

/// Decode an area's blocks (relative to `base`) from DT1 frames into its
/// untyped document.
pub fn decode_at(frames: &[Frame], map: AreaMap, base: [u8; 4]) -> Result<Value, CodecError> {
    // Read each block around the bytes the amp owns, which are not in the
    // document: a dump has them, our own writes do not.
    let blocks: Vec<Vec<u8>> = map
        .blocks
        .iter()
        .map(|b| {
            let mut d = vec![0u8; b.len()];
            for (o, fill) in b.owned {
                d[*o..*o + fill.len()].copy_from_slice(fill);
            }
            for (o, n) in b.written_runs() {
                let at = from_u28(to_u28(b.at(base)) + o as u32);
                d[o..o + n].copy_from_slice(&collect(frames, at, n)?);
            }
            Ok(d)
        })
        .collect::<Result<_, CodecError>>()?;
    map.decode(|i, _| Ok(blocks[i].as_slice()))
}

/// Whether `map` is the patch map (whose blocks are written in BTS's order).
fn is_patch(map: AreaMap) -> bool {
    map.blocks.first().map(|b| b.name) == Some("PatchName")
}

/// DT1 frames writing `doc` (a complete area document) with the area's
/// blocks relocated to `base`. `skip` names blocks to leave out; patch blocks
/// go in BTS's write order.
pub fn encode_at(
    doc: &Value,
    map: AreaMap,
    base: [u8; 4],
    id: u8,
    skip: &[&str],
) -> Result<Vec<u8>, CodecError> {
    let mut blocks = map.encode(doc)?;
    if is_patch(map) {
        blocks.sort_by_key(|(b, _)| {
            PATCH_WRITE_ORDER
                .iter()
                .position(|n| *n == b.name)
                .unwrap_or(usize::MAX)
        });
    }
    let mut out = Vec::new();
    for (b, data) in blocks {
        if skip.contains(&b.name) {
            continue;
        }
        // Bytes the amp owns are never written.
        for (o, n) in b.written_runs() {
            let at = from_u28(to_u28(b.at(base)) + o as u32);
            out.extend(data_set_frames(id, at, &data[o..o + n]));
        }
    }
    Ok(out)
}

/// Check a document against the area's typed model and return it in
/// canonical form (every field, in field order). Errors name the problem.
pub fn canonical(target: Target, doc: &Value) -> Result<Value, String> {
    use crate::mk2::doc::{Patch, Setup, System};
    fn via<T: serde::de::DeserializeOwned + serde::Serialize>(v: &Value) -> Result<Value, String> {
        let t: T = serde_norway::from_value(v.clone()).map_err(|e| e.to_string())?;
        serde_norway::to_value(t).map_err(|e| e.to_string())
    }
    match target {
        Target::Setup => via::<Setup>(doc),
        Target::System => via::<System>(doc),
        Target::Edit | Target::Stored(_) => via::<Patch>(doc),
    }
}

/// The area's initial document: BTS's init values, `INIT PATCH` as the name.
fn init_doc(map: AreaMap) -> Result<Value, CodecError> {
    let blocks: Vec<Vec<u8>> = map
        .blocks
        .iter()
        .map(|b| {
            let mut v = vec![0u8; b.len()];
            for (&o, &x) in b.reserved.iter().zip(b.reserved_init) {
                v[o] = x;
            }
            v
        })
        .collect();
    let mut blocks = blocks;
    for bind in map.binds {
        let p = map.param(bind);
        let buf = &mut blocks[bind.block];
        match p.enc {
            crate::codec::Enc::Text(n) => {
                let mut t = INIT_PATCH_NAME.as_bytes().to_vec();
                t.resize(n, b' ');
                buf[p.off..p.off + n].copy_from_slice(&t);
            }
            _ => p.encode(buf, p.init, bind.path)?,
        }
    }
    map.decode(|i, _| Ok(&blocks[i][..]))
}

impl Device for Katana {
    const NAME: &'static str = "katana";

    fn areas() -> &'static [Area] {
        AREAS
    }

    fn params() -> Params {
        crate::catalog::params()
    }

    fn catalogs() -> &'static dyn Catalogs {
        &crate::catalog::KATANA_CATALOGS
    }

    fn defaults(area: &str) -> Option<Value> {
        let t = Target::parse(area)?;
        let v = init_doc(t.map()).ok()?;
        canonical(t, &v).ok()
    }

    fn schema(area: &str) -> Option<String> {
        #[cfg(feature = "schema")]
        {
            use crate::mk2::doc::{Patch, Setup, System};
            use midi_access_core::schema::schema_json;
            Some(match Target::parse(area)? {
                Target::Setup => schema_json::<Setup>(),
                Target::System => schema_json::<System>(),
                Target::Edit | Target::Stored(_) => schema_json::<Patch>(),
            })
        }
        #[cfg(not(feature = "schema"))]
        {
            let _ = area;
            None
        }
    }

    fn request(area: &str, ch: u8) -> Result<Vec<u8>, DeviceError> {
        let t = Target::parse(area).ok_or_else(|| unknown(area))?;
        let id = device_id(ch);
        let mut out = Vec::new();
        for b in t.map().blocks {
            out.extend(request_frames(id, b.at(t.base()), b.len()));
        }
        Ok(out)
    }

    fn decode(area: &str, dump: &[u8]) -> Result<Value, DeviceError> {
        let t = Target::parse(area).ok_or_else(|| unknown(area))?;
        let v = decode_at(&dt1_frames(dump), t.map(), t.base()).map_err(dec)?;
        canonical(t, &v).map_err(dec)
    }

    fn encode(area: &str, doc: &Value, ch: u8) -> Result<Vec<u8>, DeviceError> {
        let t = Target::parse(area).ok_or_else(|| unknown(area))?;
        let v = canonical(t, doc).map_err(enc)?;
        let skip: &[&str] = match t {
            Target::Edit => &[PANEL_BLOCK],
            Target::Stored(Slot::Panel) => {
                return Err(enc(
                    "the PANEL memory is read-only here; store to A1-B4 instead",
                ));
            }
            _ => &[],
        };
        encode_at(&v, t.map(), t.base(), device_id(ch), skip).map_err(enc)
    }

    /// Copy-to-slot store: write a patch document to channel `dest` (A1–B4),
    /// panel status included. The amp's own write command (`7F 00 01 04`) is
    /// not used.
    fn store(area: &str, doc: &Value, dest: &str, ch: u8) -> Option<Result<Vec<u8>, DeviceError>> {
        let t = Target::parse(area)?;
        if !matches!(t, Target::Edit | Target::Stored(_)) {
            return Some(Err(enc(format!(
                "`{area}` has no channel to store to (a {area} write already persists)"
            ))));
        }
        Some((|| {
            let slot = Slot::parse(dest).ok_or_else(|| {
                DeviceError::Other(format!("channel must be A1-A4 or B1-B4, got {dest:?}"))
            })?;
            if slot == Slot::Panel {
                return Err(DeviceError::Other(
                    "the PANEL memory is read-only here; store to A1-B4 instead".into(),
                ));
            }
            let v = canonical(t, doc).map_err(enc)?;
            encode_at(&v, mk2::PATCH, slot.base(), device_id(ch), &[]).map_err(enc)
        })())
    }

    /// Select channel `dest` (PANEL, A1–B4) by writing the current channel.
    /// The amp ignores that write outside editor mode (session 1), so it is
    /// wrapped in editor mode on … off.
    fn recall(dest: &str, _channel: u8) -> Option<Result<Vec<Vec<u8>>, DeviceError>> {
        Some(
            Slot::parse(dest)
                .ok_or_else(|| {
                    DeviceError::Other(format!(
                        "channel must be PANEL, A1-A4 or B1-B4, got {dest:?}"
                    ))
                })
                .map(|s| {
                    vec![
                        editor_mode_frame(true),
                        select_channel_frame(s),
                        editor_mode_frame(false),
                    ]
                }),
        )
    }

    fn classify_inbound(bytes: &[u8]) -> Inbound {
        if is_identity_reply(bytes) {
            return Inbound::Identity {
                bytes: bytes.to_vec(),
                model: ModelProfile::from_identity(bytes)
                    .ok()
                    .map(|p| p.name.to_string()),
            };
        }
        use crate::inbound::{InboundMessage, classify_inbound as core};
        match core(bytes) {
            InboundMessage::DataSet {
                space,
                address,
                data,
                ..
            } => Inbound::Dump {
                area: match space {
                    AddressSpace::Setup => Some("setup".into()),
                    AddressSpace::System => Some("system".into()),
                    AddressSpace::Temporary => Some("edit".into()),
                    AddressSpace::Stored(s) => Some(s.area().into()),
                    _ => None,
                },
                address: address.to_vec(),
                data,
            },
            InboundMessage::DataRequest { address, .. } => Inbound::Request {
                address: address.to_vec(),
            },
            InboundMessage::UnparseableSysEx { bytes, .. } | InboundMessage::NonSysEx(bytes) => {
                Inbound::Other(bytes)
            }
        }
    }

    fn accepts(area: &str, doc: &Value) -> bool {
        Target::parse(area).is_some_and(|t| canonical(t, doc).is_ok())
    }
}

/// DT1 switching editor communication mode on or off (`7F 00 00 01`).
pub fn editor_mode_frame(on: bool) -> Vec<u8> {
    Frame::data_set(DEVICE_ID_DEFAULT, CMD_COMM_MODE, vec![on as u8]).encode()
}

/// DT1 selecting channel `slot` (writes the current channel number). The amp
/// only acts on it in editor mode.
pub fn select_channel_frame(slot: Slot) -> Vec<u8> {
    Frame::data_set(DEVICE_ID_DEFAULT, SETUP_BASE, vec![0x00, slot.index()]).encode()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the CLI / MCP `sync`, `--store` and `load` send must never touch the
    /// `7F` command area (running mode, patch write, temp clear, panel
    /// buttons): every DT1 lands in a data area.
    #[test]
    fn writes_never_address_the_command_area() {
        let mut sent = Vec::new();
        for a in AREAS {
            let doc = Katana::defaults(a.name).unwrap();
            if let Ok(w) = Katana::encode(a.name, &doc, 0) {
                sent.extend(split_sysex(&w));
            }
            for dest in ["A1", "b4"] {
                if let Some(Ok(r)) = Katana::store(a.name, &doc, dest, 0) {
                    sent.extend(split_sysex(&r));
                }
            }
        }
        // Recall may touch the command area only to switch editor mode, and
        // must leave it off.
        for dest in ["panel", "A1", "B4"] {
            let r = Katana::recall(dest, 0).unwrap().unwrap();
            let last = Frame::decode(r.last().unwrap()).unwrap();
            assert_eq!((last.address, last.data), (CMD_COMM_MODE, vec![0]));
            sent.extend(
                r.into_iter()
                    .filter(|f| Frame::decode(f).unwrap().address != CMD_COMM_MODE),
            );
        }
        assert!(sent.len() > 100);
        for f in &sent {
            let f = Frame::decode(f).unwrap();
            assert_eq!(f.command, CMD_DT1);
            assert!(f.address[0] < 0x7F, "{:02X?}", f.address);
        }
    }

    #[test]
    fn every_area_round_trips_through_its_defaults() {
        for a in AREAS {
            let doc = Katana::defaults(a.name).unwrap();
            assert!(Katana::accepts(a.name, &doc), "{}", a.name);
            let t = Target::parse(a.name).unwrap();
            // What the amp would send back: every block whole, status and the
            // amp's own bytes included.
            let reply: Vec<u8> = t
                .map()
                .encode(&doc)
                .unwrap()
                .into_iter()
                .flat_map(|(b, d)| data_set_frames(0, b.at(t.base()), &d))
                .collect();
            let got = Katana::decode(a.name, &reply).unwrap();
            assert_eq!(got, doc, "{}", a.name);
        }
        let edit = Katana::defaults("edit").unwrap();
        assert_eq!(edit["name"].as_str(), Some(INIT_PATCH_NAME));
        assert_eq!(edit["booster"]["booster_type"].as_u64(), Some(10));
    }

    #[test]
    fn edit_skips_the_panel_status_and_stored_patches_include_it() {
        let doc = Katana::defaults("edit").unwrap();
        let addrs = |bytes: &[u8]| -> Vec<[u8; 4]> {
            split_sysex(bytes)
                .iter()
                .map(|f| Frame::decode(f).unwrap().address)
                .collect()
        };
        let status = [0x60, 0x00, 0x06, 0x50];
        let edit = addrs(&Katana::encode("edit", &doc, 0).unwrap());
        assert!(!edit.contains(&status));
        assert_eq!(edit[0], TEMPORARY_BASE);
        let stored = addrs(&Katana::store("edit", &doc, "A1", 0).unwrap().unwrap());
        assert!(stored.contains(&[0x10, 0x01, 0x06, 0x50]));
        assert_eq!(stored.len(), edit.len() + 1);
        assert_eq!(
            addrs(&Katana::encode("a1", &doc, 0).unwrap()),
            stored,
            "sync a1 = store A1"
        );
    }

    #[test]
    fn panel_is_read_only_and_bad_destinations_are_refused() {
        let doc = Katana::defaults("edit").unwrap();
        assert!(Katana::encode("panel", &doc, 0).is_err());
        assert!(Katana::store("edit", &doc, "panel", 0).unwrap().is_err());
        for bad in ["", "A5", "C1", "x"] {
            assert!(
                Katana::store("edit", &doc, bad, 0).unwrap().is_err(),
                "{bad}"
            );
        }
        let sys = Katana::defaults("system").unwrap();
        assert!(Katana::store("system", &sys, "A1", 0).unwrap().is_err());
        assert!(Katana::store("nope", &sys, "A1", 0).is_none());
        assert!(matches!(
            Katana::request("nope", 0),
            Err(DeviceError::UnknownArea(_))
        ));
    }

    #[test]
    fn requests_chunk_large_blocks() {
        let frames = split_sysex(&Katana::request("edit", 0).unwrap());
        // 30 patch blocks; the two 225-byte FX blocks take two RQ1s each.
        assert_eq!(frames.len(), mk2::PATCH.blocks.len() + 2);
        let first = Frame::decode(&frames[0]).unwrap();
        assert_eq!(first.address, TEMPORARY_BASE);
        assert_eq!(first.data, vec![0, 0, 0, 0x10]);
        let b1 = Frame::decode(&split_sysex(&Katana::request("b1", 0).unwrap())[0]).unwrap();
        assert_eq!(b1.address, [0x10, 0x05, 0x00, 0x00]);
    }

    #[test]
    fn decode_survives_split_replies() {
        let doc = Katana::defaults("edit").unwrap();
        let blocks = mk2::PATCH
            .encode(&canonical(Target::Edit, &doc).unwrap())
            .unwrap();
        let mut dump = Vec::new();
        for (b, data) in blocks {
            let mut a = to_u28(b.at(TEMPORARY_BASE));
            for chunk in data.chunks(50) {
                dump.extend(Frame::data_set(0x10, from_u28(a), chunk.to_vec()).encode());
                a += chunk.len() as u32;
            }
        }
        assert_eq!(Katana::decode("edit", &dump).unwrap(), doc);
    }

    #[test]
    fn recall_writes_the_current_channel() {
        let frames = Katana::recall("B2", 1).unwrap().unwrap();
        let f: Vec<Frame> = frames.iter().map(|b| Frame::decode(b).unwrap()).collect();
        assert_eq!(f.len(), 3);
        assert_eq!((f[0].address, f[0].data.clone()), (CMD_COMM_MODE, vec![1]));
        assert_eq!(
            (f[1].address, f[1].data.clone()),
            (SETUP_BASE, vec![0x00, 0x06])
        );
        assert_eq!((f[2].address, f[2].data.clone()), (CMD_COMM_MODE, vec![0]));
        assert!(Katana::recall("C9", 1).unwrap().is_err());
    }

    #[test]
    fn identity_and_dump_classification() {
        let reply = [
            0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0x33, 0x03, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00,
            0xF7,
        ];
        assert!(matches!(
            Katana::classify_inbound(&reply),
            Inbound::Identity { model: Some(m), .. } if m == "KATANA-100 Mk II"
        ));
        let mut gen_x = reply;
        gen_x[10] = 0x20;
        assert!(matches!(
            Katana::classify_inbound(&gen_x),
            Inbound::Identity { model: None, .. }
        ));
        let dt1 = Frame::data_set(0x10, [0x60, 0x00, 0x00, 0x12], vec![72]).encode();
        assert!(matches!(
            Katana::classify_inbound(&dt1),
            Inbound::Dump { area: Some(a), .. } if a == "edit"
        ));
        let stored = Frame::data_set(0x10, [0x10, 0x03, 0x00, 0x00], vec![0x41]).encode();
        assert!(matches!(
            Katana::classify_inbound(&stored),
            Inbound::Dump { area: Some(a), .. } if a == "a3"
        ));
    }
}

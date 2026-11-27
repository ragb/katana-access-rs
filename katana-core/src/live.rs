//! Describe inbound parameter changes.
//!
//! In editor communication mode the amp is expected to push a DT1 for panel
//! actions (to be verified on hardware, see `docs/sysex-notes.md`).
//! [`describe`] turns one DT1 into the parameters it touches, each with a
//! document path, a spoken label and a spoken value, so a host can say
//! "Amp gain 72" as the knob turns.

use serde::Serialize;

use crate::address::{AddressSpace, to_u28};
use crate::codec::{AreaMap, Enc, Ty};
use crate::{catalog, mk2};

/// One parameter a DT1 changed.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    /// BTS's parameter id, e.g. `PRM_PREAMP_A_GAIN`.
    pub id: String,
    /// `setup`, `system` or `patch`.
    pub area: String,
    /// The stored patch (`panel`, `a1` … `b4`) when the DT1 addressed one;
    /// `None` for the temporary patch and the other areas.
    pub slot: Option<String>,
    /// Path inside the area's document, e.g. `amp.gain`, `mod.chorus.low_rate`.
    pub path: String,
    /// Spoken label, e.g. `Amp Gain`, `MOD Chorus Low rate`.
    pub label: String,
    /// Display value (`None` for text).
    pub value: Option<i64>,
    /// Spoken value: a catalog name, `on`/`off`, or the number with its sign
    /// and unit. For text, the text.
    pub display: String,
}

/// The spoken form of display value `v` of a binding.
pub fn show(ty: Ty, catalog: Option<&str>, unit: Option<&str>, min: i64, v: i64) -> String {
    if ty == Ty::Bool {
        return if v != 0 { "on" } else { "off" }.into();
    }
    if let Some(name) = catalog.and_then(|c| catalog::label(c, v)) {
        return name.to_string();
    }
    let n = if min < 0 && v > 0 {
        format!("+{v}")
    } else {
        v.to_string()
    };
    match unit {
        Some(u) => format!("{n} {u}"),
        None => n,
    }
}

fn spoken_label(group: &str, label: &str) -> String {
    if group.is_empty() {
        label.to_string()
    } else {
        format!("{group} {label}")
    }
}

fn describe_in(
    map: AreaMap,
    base: [u8; 4],
    address: [u8; 4],
    data: &[u8],
    area: &str,
    slot: Option<&str>,
) -> Vec<Change> {
    let start = to_u28(address);
    let end = start + data.len() as u32;
    let mut out = Vec::new();
    for b in map.binds {
        let p = map.param(b);
        let a = to_u28(map.blocks[b.block].at(base)) + p.off as u32;
        let w = p.enc.width() as u32;
        if a < start || a + w > end {
            continue;
        }
        let slice = &data[(a - start) as usize..(a - start + w) as usize];
        let label = spoken_label(b.group, b.label);
        if let Enc::Text(_) = p.enc {
            out.push(Change {
                id: p.id.into(),
                area: area.into(),
                slot: slot.map(Into::into),
                path: b.path.into(),
                label,
                value: None,
                display: String::from_utf8_lossy(slice).trim_end().to_string(),
            });
            continue;
        }
        let Some(v) = p.display_from_data(slice) else {
            continue;
        };
        out.push(Change {
            id: p.id.into(),
            area: area.into(),
            slot: slot.map(Into::into),
            path: b.path.into(),
            label,
            value: Some(v),
            display: show(b.ty, b.catalog, b.unit, p.min, v),
        });
    }
    out
}

/// The parameters a DT1 of `data` at `address` touches. DT1s to a stored
/// patch are mapped onto the patch layout (with [`Change::slot`] set).
/// Commands (`7F …`) and unknown addresses describe nothing.
pub fn describe(address: [u8; 4], data: &[u8]) -> Vec<Change> {
    let space = AddressSpace::classify(address);
    match space {
        AddressSpace::Setup => describe_in(mk2::SETUP, [0; 4], address, data, "setup", None),
        AddressSpace::System => describe_in(mk2::SYSTEM, [0; 4], address, data, "system", None),
        AddressSpace::Temporary => describe_in(
            mk2::PATCH,
            space.patch_base().unwrap(),
            address,
            data,
            "patch",
            None,
        ),
        AddressSpace::Stored(s) => describe_in(
            mk2::PATCH,
            space.patch_base().unwrap(),
            address,
            data,
            "patch",
            Some(s.area()),
        ),
        AddressSpace::Command | AddressSpace::Unknown => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(address: [u8; 4], data: &[u8]) -> Change {
        let c = describe(address, data);
        assert_eq!(c.len(), 1, "{c:?}");
        c.into_iter().next().unwrap()
    }

    #[test]
    fn knobs_and_types() {
        // Amp gain: Patch_0 (60 00 00 10) + 0x12.
        let c = one([0x60, 0x00, 0x00, 0x22], &[72]);
        assert_eq!(
            (c.path.as_str(), c.label.as_str(), c.display.as_str()),
            ("amp.gain", "Amp Gain", "72")
        );
        assert_eq!(c.slot, None);
        // Booster type: Patch_0 + 0x01.
        let c = one([0x60, 0x00, 0x00, 0x11], &[10]);
        assert_eq!(
            (c.label.as_str(), c.display.as_str()),
            ("Booster Type", "BLUES DRIVE")
        );
        // MOD type: Fx(1) at 60 00 01 00, + 0x01.
        let c = one([0x60, 0x00, 0x01, 0x01], &[29]);
        assert_eq!(
            (c.path.as_str(), c.display.as_str()),
            ("mod.fx_type", "CHORUS")
        );
        // FX type: Fx(2) at 60 00 03 00.
        let c = one([0x60, 0x00, 0x03, 0x01], &[38]);
        assert_eq!(
            (c.path.as_str(), c.display.as_str()),
            ("fx.fx_type", "DC-30")
        );
    }

    #[test]
    fn signs_units_switches_and_14_bit_values() {
        let c = one([0x60, 0x00, 0x00, 0x14], &[60]); // booster tone, ofs 50
        assert_eq!(c.display, "+10");
        let c = one([0x60, 0x00, 0x00, 0x10], &[1]);
        assert_eq!((c.label.as_str(), c.display.as_str()), ("Booster On", "on"));
        // Delay time: Delay(1) at 60 00 05 00, + 0x02, two 7-bit bytes.
        let c = one([0x60, 0x00, 0x05, 0x02], &[0x03, 0x10]);
        assert_eq!(
            (c.path.as_str(), c.display.as_str()),
            ("delay.time", "400 ms")
        );
        // EQ low gain (ofs 20): Patch_0 + 0x33.
        let c = one([0x60, 0x00, 0x00, 0x43], &[17]);
        assert_eq!(c.display, "-3 dB");
    }

    #[test]
    fn channel_system_stored_and_commands() {
        let c = one([0x00, 0x01, 0x00, 0x00], &[0x00, 0x05]);
        assert_eq!(
            (c.label.as_str(), c.display.as_str()),
            ("Channel", "B: CH1")
        );
        let c = one([0x00, 0x00, 0x00, 0x10], &[1]);
        assert_eq!(c.path, "global_eq.on");
        let all = describe([0x10, 0x01, 0x00, 0x00], b"CLEAN           ");
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].display, "CLEAN");
        assert_eq!(all[0].slot.as_deref(), Some("a1"));
        assert!(describe([0x7F, 0x00, 0x00, 0x01], &[1]).is_empty());
        // A whole block names every parameter in it.
        let n = describe([0x60, 0x00, 0x00, 0x10], &[0u8; 0x48]).len();
        assert!(n > 40, "{n}");
    }
}

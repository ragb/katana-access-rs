//! WASM bindings: exposes `katana-core` to the able-midi editor.
//!
//! Frame builders return complete SysEx (one or more `F0 … F7` frames
//! concatenated); decoders take the concatenated DT1 frames the amp sent.
//! Typed documents (`Patch`, `System`) render as TypeScript types through the
//! `tsify` derives in the core crate.
//!
//! Patches are addressed by area name: `edit` (the temporary patch), `panel`,
//! `a1` … `a4`, `b1` … `b4` (the stored patches).

// tsify 0.5.8 deprecates `#[tsify(into_wasm_abi)]`; keep it (moving to
// `tsify::Ts<T>` would change the wasm ABI the web editor uses).
#![allow(deprecated)]

use katana_core::address::{
    AddressSpace, CMD_COMM_LEVEL, CMD_COMM_MODE, SETUP_BASE, Slot, size_field,
};
use katana_core::device::{
    Target, canonical, data_set_frames, decode_at, dt1_frames, encode_at, request_frames,
    select_channel_frame,
};
use katana_core::mk2::{self, PANEL_BLOCK};
use katana_core::sysex::DEVICE_ID_DEFAULT;
use katana_core::{
    Change, Frame, InboundMessage, Katana, ModelProfile, Patch, System,
    classify_inbound as core_classify, identity_request,
};
use midi_access_core::Device;
use serde::Serialize;
use serde_norway::Value;
use tsify::Tsify;
use wasm_bindgen::prelude::*;

fn js_err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

fn addr4(address: &[u8]) -> Result<[u8; 4], JsError> {
    address
        .try_into()
        .map_err(|_| JsError::new("address must be 4 bytes"))
}

/// The device ID the KATANA uses (`0x10`).
#[wasm_bindgen(js_name = deviceId)]
pub fn device_id() -> u8 {
    DEVICE_ID_DEFAULT
}

// === Identity and editor mode ===

/// Universal Identity Request, broadcast.
#[wasm_bindgen(js_name = identityRequest)]
pub fn identity_request_wasm() -> Vec<u8> {
    identity_request(0x7F)
}

/// The connected amp, from its identity reply.
#[derive(Serialize, Tsify)]
#[serde(rename_all = "camelCase")]
#[tsify(into_wasm_abi)]
pub struct KatanaModel {
    /// Model name, e.g. `KATANA-100 Mk II`; `None` when not accepted.
    pub name: Option<String>,
    /// Whether the editor can work with this amp.
    pub supported: bool,
    /// Channels per bank (2 on the KATANA-50 Mk II, else 4).
    pub channels_per_bank: u8,
    /// Has a GA-FC jack.
    pub ga_fc: bool,
    /// Why the amp was refused, in plain language.
    pub error: Option<String>,
}

/// Identify an Identity Reply. `undefined` if `bytes` is not one; otherwise
/// the model, or why it is refused (another device, an unknown or unsupported
/// KATANA generation).
#[wasm_bindgen(js_name = identifyKatana)]
pub fn identify_katana(bytes: &[u8]) -> Option<KatanaModel> {
    if !katana_core::sysex::is_identity_reply(bytes) {
        return None;
    }
    Some(match ModelProfile::from_identity(bytes) {
        Ok(p) => KatanaModel {
            name: Some(p.name.into()),
            supported: true,
            channels_per_bank: p.channels_per_bank,
            ga_fc: p.ga_fc,
            error: None,
        },
        Err(e) => KatanaModel {
            name: None,
            supported: false,
            channels_per_bank: 0,
            ga_fc: false,
            error: Some(e.to_string()),
        },
    })
}

/// RQ1 for the editor communication level (BTS expects `8` from a MkII).
#[wasm_bindgen(js_name = communicationLevelRequest)]
pub fn communication_level_request() -> Vec<u8> {
    Frame::data_request(DEVICE_ID_DEFAULT, CMD_COMM_LEVEL, size_field(1)).encode()
}

/// DT1 switching editor communication mode on or off. With it on, the amp
/// pushes DT1s for panel changes. Always switch it off again when
/// disconnecting.
#[wasm_bindgen(js_name = editorModeFrame)]
pub fn editor_mode_frame(on: bool) -> Vec<u8> {
    Frame::data_set(DEVICE_ID_DEFAULT, CMD_COMM_MODE, vec![on as u8]).encode()
}

// === Raw frames ===

/// RQ1 frames for `len` bytes at `address` (split at 128 bytes).
#[wasm_bindgen(js_name = dataRequest)]
pub fn data_request(address: &[u8], len: usize) -> Result<Vec<u8>, JsError> {
    Ok(request_frames(DEVICE_ID_DEFAULT, addr4(address)?, len))
}

/// DT1 frames writing `data` at `address` (split at 128 bytes).
#[wasm_bindgen(js_name = dataSet)]
pub fn data_set(address: &[u8], data: &[u8]) -> Result<Vec<u8>, JsError> {
    Ok(data_set_frames(DEVICE_ID_DEFAULT, addr4(address)?, data))
}

// === Channels ===

/// RQ1 for the current channel.
#[wasm_bindgen(js_name = channelRequest)]
pub fn channel_request() -> Vec<u8> {
    request_frames(DEVICE_ID_DEFAULT, SETUP_BASE, 2)
}

/// The current channel's area name (`panel`, `a1` … `b4`) from the DT1 reply.
#[wasm_bindgen(js_name = decodeChannel)]
pub fn decode_channel(frames: &[u8]) -> Result<String, JsError> {
    let v = Katana::decode("setup", frames).map_err(js_err)?;
    let i = v["channel"].as_u64().unwrap_or(0) as u8;
    Ok(Slot::from_index(i)
        .ok_or_else(|| JsError::new("channel out of range"))?
        .area()
        .into())
}

/// DT1 selecting a channel (`panel`, `a1` … `b4`). The amp loads it into the
/// temporary patch; read that afterwards.
#[wasm_bindgen(js_name = selectChannelFrame)]
pub fn select_channel(area: &str) -> Result<Vec<u8>, JsError> {
    let s = Slot::parse(area).ok_or_else(|| JsError::new("channel must be panel or a1-b4"))?;
    Ok(select_channel_frame(s))
}

/// Spoken channel name (`PANEL`, `A: CH1` …) for an area name.
#[wasm_bindgen(js_name = channelLabel)]
pub fn channel_label(area: &str) -> Option<String> {
    Slot::parse(area).map(Slot::label)
}

/// Every channel area name, in stored order.
#[wasm_bindgen(js_name = channelAreas)]
pub fn channel_areas() -> Vec<String> {
    Slot::ALL.iter().map(|s| s.area().to_string()).collect()
}

// === Patches ===

fn patch_target(area: &str) -> Result<Target, JsError> {
    match Target::parse(area) {
        Some(t @ (Target::Edit | Target::Stored(_))) => Ok(t),
        _ => Err(JsError::new("patch area must be edit, panel or a1-b4")),
    }
}

fn patch_base(t: Target) -> [u8; 4] {
    match t {
        Target::Stored(s) => s.base(),
        _ => katana_core::address::TEMPORARY_BASE,
    }
}

/// RQ1 frames reading a whole patch (`edit`, `panel`, `a1` … `b4`).
#[wasm_bindgen(js_name = patchRequest)]
pub fn patch_request(area: &str) -> Result<Vec<u8>, JsError> {
    patch_target(area)?;
    Katana::request(area, 0).map_err(js_err)
}

/// Number of blocks in a patch (each answered by one or more DT1s).
#[wasm_bindgen(js_name = patchBlockCount)]
pub fn patch_block_count() -> usize {
    mk2::PATCH.blocks.len()
}

/// Decode a patch from the concatenated DT1 frames.
#[wasm_bindgen(js_name = decodePatch)]
pub fn decode_patch(frames: &[u8], area: &str) -> Result<Patch, JsError> {
    let t = patch_target(area)?;
    let v = decode_at(&dt1_frames(frames), mk2::PATCH, patch_base(t)).map_err(js_err)?;
    serde_norway::from_value(v).map_err(js_err)
}

/// DT1 frames writing `patch` to `area`. `edit` writes the temporary patch
/// (the panel status is left out, as BTS does); `a1` … `b4` save to that
/// channel. The PANEL memory is not writable.
#[wasm_bindgen(js_name = encodePatch)]
pub fn encode_patch(patch: Patch, area: &str) -> Result<Vec<u8>, JsError> {
    let t = patch_target(area)?;
    let v = serde_norway::to_value(&patch).map_err(js_err)?;
    match t {
        Target::Stored(Slot::Panel) => Err(JsError::new(
            "the PANEL memory is read-only; save to A1-B4 instead",
        )),
        Target::Edit => encode_at(
            &v,
            mk2::PATCH,
            patch_base(t),
            DEVICE_ID_DEFAULT,
            &[PANEL_BLOCK],
        )
        .map_err(js_err),
        _ => encode_at(&v, mk2::PATCH, patch_base(t), DEVICE_ID_DEFAULT, &[]).map_err(js_err),
    }
}

/// A new patch with BTS's initial values.
#[wasm_bindgen(js_name = newPatch)]
pub fn new_patch() -> Result<Patch, JsError> {
    let v = Katana::defaults("edit").ok_or_else(|| JsError::new("no defaults"))?;
    serde_norway::from_value(v).map_err(js_err)
}

/// Which patch a DT1 address falls in: `edit`, `panel`, `a1` … `b4`;
/// `undefined` outside patch space.
#[wasm_bindgen(js_name = patchOfAddress)]
pub fn patch_of_address(address: &[u8]) -> Option<String> {
    match AddressSpace::classify(addr4(address).ok()?) {
        AddressSpace::Temporary => Some("edit".into()),
        AddressSpace::Stored(s) => Some(s.area().into()),
        _ => None,
    }
}

/// The group key (e.g. `chorus`) holding the parameters of MOD/FX type
/// `fx_type`, so an editor shows only the active type's controls.
#[wasm_bindgen(js_name = fxTypeGroup)]
pub fn fx_type_group(fx_type: i32) -> Option<String> {
    mk2::map::FX_TYPE_GROUPS
        .iter()
        .find(|(v, _)| *v == i64::from(fx_type))
        .map(|(_, g)| g.to_string())
}

// === System ===

/// RQ1 frames for every system block.
#[wasm_bindgen(js_name = systemRequest)]
pub fn system_request() -> Result<Vec<u8>, JsError> {
    Katana::request("system", 0).map_err(js_err)
}

/// Number of blocks in the system area.
#[wasm_bindgen(js_name = systemBlockCount)]
pub fn system_block_count() -> usize {
    mk2::SYSTEM.blocks.len()
}

/// Decode the system area from the concatenated DT1 frames.
#[wasm_bindgen(js_name = decodeSystem)]
pub fn decode_system(frames: &[u8]) -> Result<System, JsError> {
    let v = Katana::decode("system", frames).map_err(js_err)?;
    serde_norway::from_value(v).map_err(js_err)
}

/// DT1 frames writing the system area.
#[wasm_bindgen(js_name = encodeSystem)]
pub fn encode_system(system: System) -> Result<Vec<u8>, JsError> {
    let v = serde_norway::to_value(&system).map_err(js_err)?;
    Katana::encode("system", &v, 0).map_err(js_err)
}

/// BTS's initial system settings (for offline mode).
#[wasm_bindgen(js_name = newSystem)]
pub fn new_system() -> Result<System, JsError> {
    let v = Katana::defaults("system").ok_or_else(|| JsError::new("no defaults"))?;
    serde_norway::from_value(v).map_err(js_err)
}

// === Live changes ===

/// Describe one inbound DT1 as the parameters it changed, with labels and
/// spoken values ("Amp Gain", "72").
#[wasm_bindgen(js_name = describeDataSet)]
pub fn describe_data_set(address: &[u8], data: &[u8]) -> Result<Vec<Change>, JsError> {
    Ok(katana_core::describe(addr4(address)?, data))
}

// === Catalog / metadata ===

/// The catalog bundle `{ device, params, catalogs, defaults }`.
#[wasm_bindgen(js_name = catalog)]
pub fn catalog() -> Result<JsValue, JsError> {
    serde_wasm_bindgen::to_value(&katana_core::catalog::bundle()).map_err(js_err)
}

/// The parameter table: `[{ path, label, group, help, level?, kind?, catalog? }]`.
#[wasm_bindgen(js_name = paramCatalog)]
pub fn param_catalog() -> Result<JsValue, JsError> {
    serde_wasm_bindgen::to_value(katana_core::catalog::params().0).map_err(js_err)
}

/// Help text for a field path, e.g. `"patch.amp.gain"`.
#[wasm_bindgen(js_name = fieldHelp)]
pub fn field_help(path: &str) -> Option<String> {
    katana_core::catalog::params().help(path).map(String::from)
}

/// What a catalog value is, e.g. `valueHelp("booster_type", 10)` describes
/// BLUES DRIVE; for the type catalogs (booster, MOD/FX, delay, reverb, amp,
/// pedal FX and the per-type modes). `undefined` when there is no text.
#[wasm_bindgen(js_name = valueHelp)]
pub fn value_help(catalog: &str, value: u8) -> Option<String> {
    katana_core::mk2::help::value_help(catalog, value).map(String::from)
}

/// One catalog entry.
#[derive(Serialize, Tsify)]
#[tsify(into_wasm_abi)]
pub struct CatalogEntry {
    pub value: i64,
    pub label: String,
}

/// A catalog's entries, in value order (catalogs may skip values).
#[wasm_bindgen(js_name = catalogEntries)]
pub fn catalog_entries(name: &str) -> Vec<CatalogEntry> {
    katana_core::catalog::catalog(name)
        .map(|c| {
            c.entries
                .iter()
                .map(|(v, l)| CatalogEntry {
                    value: *v,
                    label: (*l).into(),
                })
                .collect()
        })
        .unwrap_or_default()
}

// === YAML ===

#[wasm_bindgen(js_name = patchToYaml)]
pub fn patch_to_yaml(patch: Patch) -> Result<String, JsError> {
    katana_core::yaml::patch_to_yaml(&patch).map_err(js_err)
}

/// Parse a patch from YAML; value names (`booster_type: BLUES DRIVE`) are
/// resolved to numbers first.
#[wasm_bindgen(js_name = patchFromYaml)]
pub fn patch_from_yaml(text: &str) -> Result<Patch, JsError> {
    let resolved = resolve(text)?;
    let v: Value = serde_norway::from_str(&resolved).map_err(js_err)?;
    let v = canonical(Target::Edit, &v).map_err(|e| JsError::new(&e))?;
    serde_norway::from_value(v).map_err(js_err)
}

#[wasm_bindgen(js_name = systemToYaml)]
pub fn system_to_yaml(system: System) -> Result<String, JsError> {
    katana_core::yaml::system_to_yaml(&system).map_err(js_err)
}

#[wasm_bindgen(js_name = systemFromYaml)]
pub fn system_from_yaml(text: &str) -> Result<System, JsError> {
    let resolved = resolve(text)?;
    katana_core::yaml::system_from_yaml(&resolved).map_err(js_err)
}

fn resolve(text: &str) -> Result<String, JsError> {
    midi_access_core::resolve_names_str(
        text,
        katana_core::catalog::params(),
        &katana_core::KATANA_CATALOGS,
    )
    .map_err(js_err)
}

// === BOSS TONE STUDIO livesets (.tsl) ===

/// A patch read from a liveset.
#[derive(Serialize, Tsify)]
#[tsify(into_wasm_abi)]
pub struct LivesetPatch {
    pub patch: Patch,
    /// BTS's memo, as JSON text.
    pub memo: Option<String>,
}

/// A liveset read from a `.tsl` file.
#[derive(Serialize, Tsify)]
#[tsify(into_wasm_abi)]
pub struct Liveset {
    pub name: String,
    pub patches: Vec<LivesetPatch>,
}

/// Read a BOSS TONE STUDIO for KATANA MkII liveset (`.tsl`).
#[wasm_bindgen(js_name = importLiveset)]
pub fn import_liveset(text: &str) -> Result<Liveset, JsError> {
    let set = katana_core::tsl::parse(text).map_err(js_err)?;
    Ok(Liveset {
        name: set.name,
        patches: set
            .patches
            .into_iter()
            .map(|p| {
                Ok(LivesetPatch {
                    patch: serde_norway::from_value(p.patch).map_err(js_err)?,
                    memo: p.memo,
                })
            })
            .collect::<Result<_, JsError>>()?,
    })
}

/// Write patches as a `.tsl` liveset BOSS TONE STUDIO can import.
#[wasm_bindgen(js_name = exportLiveset)]
pub fn export_liveset(name: &str, patches: Vec<Patch>) -> Result<String, JsError> {
    let docs: Vec<Value> = patches
        .iter()
        .map(serde_norway::to_value)
        .collect::<Result<_, _>>()
        .map_err(js_err)?;
    katana_core::tsl::write(name, &docs).map_err(js_err)
}

// === Inbound classification ===

#[derive(Serialize, Tsify)]
#[tsify(into_wasm_abi)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WasmInbound {
    DataSet {
        #[tsify(type = "Uint8Array")]
        address: Vec<u8>,
        #[tsify(type = "Uint8Array")]
        data: Vec<u8>,
    },
    DataRequest {
        #[tsify(type = "Uint8Array")]
        address: Vec<u8>,
    },
    Other,
}

/// Classify a complete inbound MIDI message.
#[wasm_bindgen(js_name = classifyInbound)]
pub fn classify_inbound(bytes: &[u8]) -> WasmInbound {
    match core_classify(bytes) {
        InboundMessage::DataSet { address, data, .. } => WasmInbound::DataSet {
            address: address.to_vec(),
            data,
        },
        InboundMessage::DataRequest { address, .. } => WasmInbound::DataRequest {
            address: address.to_vec(),
        },
        _ => WasmInbound::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn fx_groups_and_catalogs() {
        assert_eq!(fx_type_group(29).as_deref(), Some("chorus"));
        assert_eq!(fx_type_group(38).as_deref(), Some("dc_30"));
        assert_eq!(fx_type_group(5), None);
        let e = catalog_entries("reverb_type");
        assert_eq!(e[0].value, 1);
        assert_eq!(e[0].label, "ROOM");
    }

    #[wasm_bindgen_test]
    fn channels_and_patch_addresses() {
        assert_eq!(channel_areas().len(), 9);
        assert_eq!(channel_label("b2").as_deref(), Some("B: CH2"));
        assert_eq!(
            patch_of_address(&[0x60, 0, 0x01, 0]).as_deref(),
            Some("edit")
        );
        assert_eq!(patch_of_address(&[0x10, 0x08, 0, 0]).as_deref(), Some("b4"));
        assert_eq!(patch_of_address(&[0x00, 0, 0, 0]), None);
        let f = select_channel("a3").unwrap();
        assert_eq!(&f[8..14], &[0x00, 0x01, 0x00, 0x00, 0x00, 0x03]);
    }

    #[wasm_bindgen_test]
    fn identity() {
        let mut r = vec![
            0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0x33, 0x03, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00,
            0xF7,
        ];
        let m = identify_katana(&r).unwrap();
        assert!(m.supported);
        assert_eq!(m.name.as_deref(), Some("KATANA-100 Mk II"));
        r[10] = 0x30;
        let m = identify_katana(&r).unwrap();
        assert!(!m.supported && m.error.is_some());
        assert!(identify_katana(&[0xF0, 0x41, 0xF7]).is_none());
    }
}

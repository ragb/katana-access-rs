//! KATANA MkII document types, **generated** by `tools/gen/gen_map.py`.
//! Do not edit by hand: regenerate instead.
//!
//! These types define the YAML/JSON shape (serde), its JSON Schema and its
//! TypeScript types. Bytes are handled table-driven by [`crate::codec`] from
//! the bindings in [`super::map`]; the types only validate a document.

#![allow(clippy::struct_excessive_bools)]
#![cfg_attr(rustfmt, rustfmt_skip)]

use serde::{Deserialize, Serialize};

/// Bytes of each block that no named parameter covers (padding and
/// parameters BTS does not name), as hex. Kept so a dump re-encodes
/// byte-exact; an empty string writes BTS's initial values.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SetupReserved {
}

/// `root`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// Channel, 0..=8, catalog `channel`.
    pub channel: u8,
    #[serde(default)]
    pub reserved: SetupReserved,
}

/// `usb`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usb {
    /// USB in out mode, 0..=0.
    pub in_out_mode: u8,
    /// USB input level, -20..=20.
    pub input_level: i8,
    /// USB out level, 0..=100, catalog `usb_level`.
    pub out_lev: u8,
    /// USB mix level, 0..=100, catalog `usb_level`.
    pub mix_lev: u8,
    /// USB dir monitor, 1..=1.
    pub dir_monitor: u8,
    /// USB dir monitor cmd, 0..=0.
    pub dir_monitor_cmd: u8,
    /// USB loopback.
    pub loopback: bool,
    /// Usb2 out level, 0..=100, catalog `usb_level`.
    #[serde(rename = "2_out_lev")]
    pub _2_out_lev: u8,
}

/// `global_eq`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalEq {
    /// On.
    pub on: bool,
    /// Type, 0..=1, catalog `eq_type`.
    pub eq_type: u8,
    /// Position, 0..=3, catalog `eq_location`.
    pub location: u8,
    /// Low cut, 0..=17, catalog `low_cut`.
    pub peq_low_cut: u8,
    /// Low gain, -20..=20 dB.
    pub peq_low_gain: i8,
    /// Low-mid freq, 0..=27, catalog `eq_freq`.
    pub peq_lowmid_freq: u8,
    /// Low-mid q, 0..=5, catalog `eq_q`.
    pub peq_lowmid_q: u8,
    /// Low-mid gain, -20..=20 dB.
    pub peq_lowmid_gain: i8,
    /// High-mid freq, 0..=27, catalog `eq_freq`.
    pub peq_highmid_freq: u8,
    /// High-mid q, 0..=5, catalog `eq_q`.
    pub peq_highmid_q: u8,
    /// High-mid gain, -20..=20 dB.
    pub peq_highmid_gain: i8,
    /// High gain, -20..=20 dB.
    pub peq_high_gain: i8,
    /// High cut, 0..=14, catalog `high_cut`.
    pub peq_high_cut: u8,
    /// Level, -20..=20 dB.
    pub peq_level: i8,
    /// 31Hz, -24..=24 dB.
    pub geq_band1: i8,
    /// 62Hz, -24..=24 dB.
    pub geq_band2: i8,
    /// 125Hz, -24..=24 dB.
    pub geq_band3: i8,
    /// 250Hz, -24..=24 dB.
    pub geq_band4: i8,
    /// 500Hz, -24..=24 dB.
    pub geq_band5: i8,
    /// 1KHz, -24..=24 dB.
    pub geq_band6: i8,
    /// 2KHz, -24..=24 dB.
    pub geq_band7: i8,
    /// 4KHz, -24..=24 dB.
    pub geq_band8: i8,
    /// 8KHz, -24..=24 dB.
    pub geq_band9: i8,
    /// 16KHz, -24..=24 dB.
    pub geq_band10: i8,
    /// Level, -24..=24 dB.
    pub geq_level: i8,
}

/// `line_out.custom_1`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineOutCustomMic {
    /// Mic type, 0..=4, catalog `mic_type`.
    pub mic_type: u8,
    /// Mic distance, 0..=20, catalog `mic_distance`.
    pub mic_distance: u8,
    /// Mic position, 0..=10, catalog `mic_position`.
    pub mic_position: u8,
}

/// `line_out`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineOut {
    /// Line out air feel, 0..=2, catalog `air_feel`.
    pub air_feel: u8,
    /// Custom.
    pub custom: bool,
    /// Custom select, 0..=1, catalog `custom_select`.
    pub custom_select: u8,
    pub custom_1: LineOutCustomMic,
    pub custom_2: LineOutCustomMic,
}

/// `power_amp_in`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerAmpIn {
    /// Type, 0..=4, catalog `cab_eq_type`.
    pub cab_eq_type: u8,
    /// Freq, 1..=100 Hz.
    pub cab_eq_freq: u8,
    /// Level, -20..=20.
    pub cab_eq_level: i8,
}

/// `tone_shape_1`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToneShape {
    /// Type, 0..=1, catalog `eq_type`.
    pub tone_shape_type: u8,
    /// Position, 0..=3, catalog `eq_location`.
    pub location: u8,
    /// Low cut, 0..=17, catalog `low_cut`.
    pub peq_low_cut: u8,
    /// Low gain, -20..=20 dB.
    pub peq_low_gain: i8,
    /// Low-mid freq, 0..=27, catalog `eq_freq`.
    pub peq_lowmid_freq: u8,
    /// Low-mid q, 0..=5, catalog `eq_q`.
    pub peq_lowmid_q: u8,
    /// Low-mid gain, -20..=20 dB.
    pub peq_lowmid_gain: i8,
    /// High-mid freq, 0..=27, catalog `eq_freq`.
    pub peq_highmid_freq: u8,
    /// High-mid q, 0..=5, catalog `eq_q`.
    pub peq_highmid_q: u8,
    /// High-mid gain, -20..=20 dB.
    pub peq_highmid_gain: i8,
    /// High gain, -20..=20 dB.
    pub peq_high_gain: i8,
    /// High cut, 0..=14, catalog `high_cut`.
    pub peq_high_cut: u8,
    /// Level, -20..=20 dB.
    pub peq_level: i8,
    /// 31Hz, -24..=24 dB.
    pub geq_band1: i8,
    /// 62Hz, -24..=24 dB.
    pub geq_band2: i8,
    /// 125Hz, -24..=24 dB.
    pub geq_band3: i8,
    /// 250Hz, -24..=24 dB.
    pub geq_band4: i8,
    /// 500Hz, -24..=24 dB.
    pub geq_band5: i8,
    /// 1KHz, -24..=24 dB.
    pub geq_band6: i8,
    /// 2KHz, -24..=24 dB.
    pub geq_band7: i8,
    /// 4KHz, -24..=24 dB.
    pub geq_band8: i8,
    /// 8KHz, -24..=24 dB.
    pub geq_band9: i8,
    /// 16KHz, -24..=24 dB.
    pub geq_band10: i8,
    /// Level, -24..=24 dB.
    pub geq_level: i8,
}

/// `ga_fc`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GaFc {
    /// GA-FC sw1, 0..=9, catalog `ga_fc_function`.
    pub sw1: u8,
    /// GA-FC sw2, 0..=9, catalog `ga_fc_function`.
    pub sw2: u8,
    /// GA-FC sw3, 0..=9, catalog `ga_fc_function`.
    pub sw3: u8,
    /// GA-FC sw4, 0..=9, catalog `ga_fc_function`.
    pub sw4: u8,
    /// GA-FC sw5, 0..=9, catalog `ga_fc_function`.
    pub sw5: u8,
}

/// `midi`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Midi {
    /// Rx channel, 0..=15, catalog `midi_channel`.
    pub rx_channel: u8,
    /// RxCcBoosterSw, 0..=62, catalog `cc_number`.
    pub cc_boost_sw: u8,
    /// RxCcModSw, 0..=62, catalog `cc_number`.
    pub cc_mod_sw: u8,
    /// RxCcFxSw, 0..=62, catalog `cc_number`.
    pub cc_fx_sw: u8,
    /// RxCcDelaySw, 0..=62, catalog `cc_number`.
    pub cc_delay_sw: u8,
    /// RxCcReverbSw, 0..=62, catalog `cc_number`.
    pub cc_reverb_sw: u8,
    /// RxCcSendReturnSw, 0..=62, catalog `cc_number`.
    pub cc_xlp_sw: u8,
    /// RxCcExpPedal, 0..=62, catalog `cc_number`.
    pub cc_exppedal: u8,
    /// RxCcGafcExp1, 0..=62, catalog `cc_number`.
    pub cc_gafcexp1: u8,
    /// RxCcGafcExp2, 0..=62, catalog `cc_number`.
    pub cc_gafcexp2: u8,
    /// RxCcGafcFs1, 0..=62, catalog `cc_number`.
    pub cc_gafcfs1: u8,
    /// RxCcGafcFs2, 0..=62, catalog `cc_number`.
    pub cc_gafcfs2: u8,
    /// RxPcPanel, 0..=127, catalog `pc_number`.
    pub pc_panel: u8,
    /// RxPcACh1, 0..=127, catalog `pc_number`.
    pub pc_a1: u8,
    /// RxPcACh2, 0..=127, catalog `pc_number`.
    pub pc_a2: u8,
    /// RxPcACh3, 0..=127, catalog `pc_number`.
    pub pc_a3: u8,
    /// RxPcACh4, 0..=127, catalog `pc_number`.
    pub pc_a4: u8,
    /// RxPcBCh1, 0..=127, catalog `pc_number`.
    pub pc_b1: u8,
    /// RxPcBCh2, 0..=127, catalog `pc_number`.
    pub pc_b2: u8,
    /// RxPcBCh3, 0..=127, catalog `pc_number`.
    pub pc_b3: u8,
    /// RxPcBCh4, 0..=127, catalog `pc_number`.
    pub pc_b4: u8,
    /// RxCcGafcExp3, 0..=62, catalog `cc_number`.
    pub cc_gafcexp3: u8,
    /// RxCcGafcExExp1, 0..=62, catalog `cc_number`.
    pub cc_gafcexexp1: u8,
    /// RxCcGafcExExp2, 0..=62, catalog `cc_number`.
    pub cc_gafcexexp2: u8,
    /// RxCcGafcExExp3, 0..=62, catalog `cc_number`.
    pub cc_gafcexexp3: u8,
    /// RxCcGafcFs3, 0..=62, catalog `cc_number`.
    pub cc_gafcfs3: u8,
    /// RxCcGafcExFs1, 0..=62, catalog `cc_number`.
    pub cc_gafcexfs1: u8,
    /// RxCcGafcExFs2, 0..=62, catalog `cc_number`.
    pub cc_gafcexfs2: u8,
    /// RxCcGafcExFs3, 0..=62, catalog `cc_number`.
    pub cc_gafcexfs3: u8,
}

/// Bytes of each block that no named parameter covers (padding and
/// parameters BTS does not name), as hex. Kept so a dump re-encodes
/// byte-exact; an empty string writes BTS's initial values.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SystemReserved {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system: String,
}

/// `root`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct System {
    pub usb: Usb,
    pub global_eq: GlobalEq,
    pub line_out: LineOut,
    /// Expand mode, 0..=1.
    pub expand_mode: u8,
    pub power_amp_in: PowerAmpIn,
    /// EQ select, 0..=2.
    pub tone_shape_select: u8,
    /// Half power adjust, 0..=8, catalog `power_control`.
    pub power_control: u8,
    pub tone_shape_1: ToneShape,
    pub tone_shape_2: ToneShape,
    pub tone_shape_3: ToneShape,
    pub ga_fc: GaFc,
    pub midi: Midi,
    #[serde(default)]
    pub reserved: SystemReserved,
}

/// `booster`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Booster {
    /// On.
    pub on: bool,
    /// Type, 0..=25, catalog `booster_type`.
    pub booster_type: u8,
    /// Drive, 0..=120.
    pub drive: u8,
    /// Bottom, -50..=50.
    pub bottom: i8,
    /// Tone, -50..=50.
    pub tone: i8,
    /// Solo.
    pub solo_sw: bool,
    /// Solo level, 0..=100.
    pub solo_level: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `amp`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amp {
    /// Preamp type, 0..=32, catalog `preamp_type`.
    pub preamp_type: u8,
    /// Gain, 0..=120.
    pub gain: u8,
    /// Bass, 0..=100.
    pub bass: u8,
    /// Middle, 0..=100.
    pub middle: u8,
    /// Treble, 0..=100.
    pub treble: u8,
    /// Presence, 0..=100.
    pub presence: u8,
    /// Level, 0..=100.
    pub level: u8,
    /// Bright, 0..=1.
    pub bright: u8,
    /// Solo.
    pub solo_sw: bool,
    /// Solo level, 0..=100.
    pub solo_level: u8,
    /// Cabinet resonance, 0..=2, catalog `cabinet_resonance`.
    pub cabinet_resonance: u8,
}

/// `eq`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eq {
    /// On.
    pub on: bool,
    /// Type, 0..=1, catalog `eq_type`.
    pub eq_type: u8,
    /// Low cut, 0..=17, catalog `low_cut`.
    pub eq_low_cut: u8,
    /// Low gain, -20..=20 dB.
    pub low_gain: i8,
    /// Low-mid freq, 0..=27, catalog `eq_freq`.
    pub lowmid_freq: u8,
    /// Low-mid q, 0..=5, catalog `eq_q`.
    pub lowmid_q: u8,
    /// Low-mid gain, -20..=20 dB.
    pub lowmid_gain: i8,
    /// High-mid freq, 0..=27, catalog `eq_freq`.
    pub highmid_freq: u8,
    /// High-mid q, 0..=5, catalog `eq_q`.
    pub highmid_q: u8,
    /// High-mid gain, -20..=20 dB.
    pub highmid_gain: i8,
    /// High gain, -20..=20 dB.
    pub high_gain: i8,
    /// High cut, 0..=14, catalog `high_cut`.
    pub high_cut: u8,
    /// Level, -20..=20 dB.
    pub level: i8,
    /// 31Hz, -24..=24 dB.
    pub geq_band1: i8,
    /// 62Hz, -24..=24 dB.
    pub geq_band2: i8,
    /// 125Hz, -24..=24 dB.
    pub geq_band3: i8,
    /// 250Hz, -24..=24 dB.
    pub geq_band4: i8,
    /// 500Hz, -24..=24 dB.
    pub geq_band5: i8,
    /// 1KHz, -24..=24 dB.
    pub geq_band6: i8,
    /// 2KHz, -24..=24 dB.
    pub geq_band7: i8,
    /// 4KHz, -24..=24 dB.
    pub geq_band8: i8,
    /// 8KHz, -24..=24 dB.
    pub geq_band9: i8,
    /// 16KHz, -24..=24 dB.
    pub geq_band10: i8,
    /// Level, -24..=24 dB.
    pub geq_level: i8,
}

/// `mod.t_wah`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TWah {
    /// Mode, 0..=1, catalog `t_wah_mode`.
    pub t_wah_mode: u8,
    /// Polarity, 0..=1, catalog `polarity`.
    pub polarity: u8,
    /// Sens, 0..=100.
    pub sens: u8,
    /// Freq, 0..=100.
    pub freq: u8,
    /// Peak, 0..=100.
    pub peak: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
    /// Effect level, 0..=100.
    pub level: u8,
}

/// `mod.auto_wah`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoWah {
    /// Mode, 0..=1, catalog `t_wah_mode`.
    pub auto_wah_mode: u8,
    /// Freq, 0..=100.
    pub freq: u8,
    /// Peak, 0..=100.
    pub peak: u8,
    /// Rate, 0..=100.
    pub rate: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Diret mix, 0..=100.
    pub direct_mix: u8,
    /// Effect level, 0..=100.
    pub level: u8,
}

/// `mod.pedal_wah`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedalWah {
    /// Type, 0..=5, catalog `pedal_wah_type`.
    pub pedal_wah_type: u8,
    /// Pedal pos, 0..=100.
    pub pdlpos: u8,
    /// Pedal min, 0..=100.
    pub min: u8,
    /// Pedal max, 0..=100.
    pub max: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.comp`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comp {
    /// Type, 0..=6, catalog `comp_type`.
    pub comp_type: u8,
    /// Sustain, 0..=100.
    pub sustain: u8,
    /// Attack, 0..=100.
    pub attack: u8,
    /// Tone, -50..=50.
    pub tone: i8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.limiter`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limiter {
    /// Type, 0..=2, catalog `limiter_type`.
    pub limiter_type: u8,
    /// Attack, 0..=100.
    pub attack: u8,
    /// Threshold, 0..=100.
    pub threshold: u8,
    /// Ratio, 0..=17, catalog `ratio`.
    pub ratio: u8,
    /// Release, 0..=100.
    pub release: u8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.graphic_eq`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphicEq {
    /// 31Hz, -20..=20 dB.
    pub band1: i8,
    /// 62Hz, -20..=20 dB.
    pub band2: i8,
    /// 125Hz, -20..=20 dB.
    pub band3: i8,
    /// 250Hz, -20..=20 dB.
    pub band4: i8,
    /// 500Hz, -20..=20 dB.
    pub band5: i8,
    /// 1kHz, -20..=20 dB.
    pub band6: i8,
    /// 2kHz, -20..=20 dB.
    pub band7: i8,
    /// 4kHz, -20..=20 dB.
    pub band8: i8,
    /// 8kHz, -20..=20 dB.
    pub band9: i8,
    /// 16kHz, -20..=20 dB.
    pub band10: i8,
    /// Level, -20..=20 dB.
    pub level: i8,
}

/// `mod.parametric_eq`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParametricEq {
    /// Low cut, 0..=17, catalog `low_cut`.
    pub parametric_eq_low_cut: u8,
    /// Low gain, -20..=20 dB.
    pub low_gain: i8,
    /// Low-mid freq, 0..=27, catalog `eq_freq`.
    pub lowmid_freq: u8,
    /// Low-mid q, 0..=5, catalog `eq_q`.
    pub lowmid_q: u8,
    /// Low-mid gain, -20..=20 dB.
    pub lowmid_gain: i8,
    /// High-mid freq, 0..=27, catalog `eq_freq`.
    pub highmid_freq: u8,
    /// High-mid q, 0..=5, catalog `eq_q`.
    pub highmid_q: u8,
    /// High-mid gain, -20..=20 dB.
    pub highmid_gain: i8,
    /// High gain, -20..=20 dB.
    pub high_gain: i8,
    /// High cut, 0..=14, catalog `high_cut`.
    pub high_cut: u8,
    /// Level, -20..=20 dB.
    pub level: i8,
}

/// `mod.guitar_sim`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuitarSim {
    /// Type, 0..=7, catalog `guitar_sim_type`.
    pub guitar_sim_type: u8,
    /// Low, -50..=50.
    pub low: i8,
    /// High, -50..=50.
    pub high: i8,
    /// Level, 0..=100.
    pub level: u8,
    /// Body, 0..=100.
    pub body: u8,
}

/// `mod.slow_gear`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlowGear {
    /// Sens, 0..=100.
    pub sens: u8,
    /// Rise time, 0..=100.
    pub risetime: u8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.wave_synth`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveSynth {
    /// Wave, 0..=1, catalog `wave`.
    pub wave: u8,
    /// Cutoff, 0..=100.
    pub cutoff: u8,
    /// Resonance, 0..=100.
    pub resonance: u8,
    /// Filter sens, 0..=100.
    pub flt_sens: u8,
    /// Filter decay, 0..=100.
    pub flt_decay: u8,
    /// Filter depth, 0..=100.
    pub flt_depth: u8,
    /// Synth level, 0..=100.
    pub syn_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.octave`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Octave {
    /// Range, 0..=3, catalog `range`.
    pub range: u8,
    /// Effect level, 0..=100.
    pub level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.pitch_shifter`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PitchShifter {
    /// Voice, 0..=1, catalog `voice`.
    pub voice: u8,
    /// PS1:mode, 0..=3, catalog `mode1`.
    pub mode1: u8,
    /// PS1:pitch, -24..=24.
    pub pitch1: i8,
    /// PS1:fine, -50..=50.
    pub fine1: i8,
    /// PS1:pre delay, 0..=300 ms.
    pub predelay1: u16,
    /// PS1:level, 0..=100.
    pub level1: u8,
    /// PS2:mode, 0..=3, catalog `mode1`.
    pub mode2: u8,
    /// PS2:pitch, -24..=24.
    pub pitch2: i8,
    /// PS2:fine, -50..=50.
    pub fine2: i8,
    /// PS2:pre delay, 0..=300 ms.
    pub predelay2: u16,
    /// PS2:level, 0..=100.
    pub level2: u8,
    /// PS1:feedback, 0..=100.
    pub feedback: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.harmonist`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Harmonist {
    /// Voice, 0..=1, catalog `voice`.
    pub voice: u8,
    /// HR1:harmony, 0..=29, catalog `harmony1`.
    pub harmony1: u8,
    /// HR1:pre delay, 0..=300 ms.
    pub predelay1: u16,
    /// HR1:level, 0..=100.
    pub level1: u8,
    /// HR2:harmony, 0..=29, catalog `harmony1`.
    pub harmony2: u8,
    /// HR2:predelay, 0..=300 ms.
    pub predelay2: u16,
    /// HR2:level, 0..=100.
    pub level2: u8,
    /// HR1:feedback, 0..=100.
    pub feedback: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
    /// HR1:c, -24..=24.
    pub v1_harm_1: i8,
    /// HR1:Db, -24..=24.
    pub v1_harm_2: i8,
    /// HR1:d, -24..=24.
    pub v1_harm_3: i8,
    /// HR1:Eb, -24..=24.
    pub v1_harm_4: i8,
    /// HR1:e, -24..=24.
    pub v1_harm_5: i8,
    /// HR1:f, -24..=24.
    pub v1_harm_6: i8,
    /// HR1:f#, -24..=24.
    pub v1_harm_7: i8,
    /// HR1:g, -24..=24.
    pub v1_harm_8: i8,
    /// HR1:Ab, -24..=24.
    pub v1_harm_9: i8,
    /// HR1:a, -24..=24.
    pub v1_harm_10: i8,
    /// HR1:Bb, -24..=24.
    pub v1_harm_11: i8,
    /// HR1:b, -24..=24.
    pub v1_harm_12: i8,
    /// HR2:c, -24..=24.
    pub v2_harm_1: i8,
    /// HR2:Db, -24..=24.
    pub v2_harm_2: i8,
    /// HR2:d, -24..=24.
    pub v2_harm_3: i8,
    /// HR2:Eb, -24..=24.
    pub v2_harm_4: i8,
    /// HR2:e, -24..=24.
    pub v2_harm_5: i8,
    /// HR2:f, -24..=24.
    pub v2_harm_6: i8,
    /// HR2:f#, -24..=24.
    pub v2_harm_7: i8,
    /// HR2:g, -24..=24.
    pub v2_harm_8: i8,
    /// HR2:Ab, -24..=24.
    pub v2_harm_9: i8,
    /// HR2:a, -24..=24.
    pub v2_harm_10: i8,
    /// HR2:Bb, -24..=24.
    pub v2_harm_11: i8,
    /// HR2:b, -24..=24.
    pub v2_harm_12: i8,
}

/// `mod.ac_processor`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcProcessor {
    /// Type, 0..=3, catalog `ac_processor_type`.
    pub ac_processor_type: u8,
    /// Bass, -50..=50.
    pub bass: i8,
    /// Middle, -50..=50.
    pub mid: i8,
    /// Middle freq, 0..=27, catalog `eq_freq`.
    pub mid_f: u8,
    /// Treble, -50..=50.
    pub treble: i8,
    /// Presence, -50..=50.
    pub presence: i8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.phaser`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phaser {
    /// Type, 0..=3, catalog `phaser_type`.
    pub phaser_type: u8,
    /// Rate, 0..=100.
    pub rate: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Manual, 0..=100.
    pub manual: u8,
    /// Resonance, 0..=100.
    pub resonance: u8,
    /// Step rate, -1..=100, catalog `steprate`.
    pub steprate: i8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.flanger`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flanger {
    /// Rate, 0..=100.
    pub rate: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Manual, 0..=100.
    pub manual: u8,
    /// Resonance, 0..=100.
    pub resonance: u8,
    /// Low cut, 0..=10, catalog `flanger_low_cut`.
    pub flanger_low_cut: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.tremolo`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tremolo {
    /// Wave shape, 0..=100.
    pub waveshape: u8,
    /// Rate, 0..=100.
    pub rate: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.rotary`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rotary {
    /// Rate, 0..=100.
    pub rate_fast: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.uni_v`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UniV {
    /// Rate, 0..=100.
    pub rate: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.slicer`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slicer {
    /// Pattern, 0..=19, catalog `slicer_pattern`.
    pub slicer_pattern: u8,
    /// Rate, 0..=100.
    pub rate: u8,
    /// Trigger sens, 0..=100.
    pub trigsens: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.ring_mod`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RingMod {
    /// Mode, 0..=1, catalog `ring_mod_mode`.
    pub ring_mod_mode: u8,
    /// Frequency, 0..=100.
    pub freq: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.humanizer`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Humanizer {
    /// Mode, 0..=1, catalog `humanizer_mode`.
    pub humanizer_mode: u8,
    /// Vowel1, 0..=4, catalog `vowel1`.
    pub vowel1: u8,
    /// Vowel2, 0..=4, catalog `vowel1`.
    pub vowel2: u8,
    /// Sens, 0..=100.
    pub sens: u8,
    /// Rate, 0..=100.
    pub rate: u8,
    /// Depth, 0..=100.
    pub depth: u8,
    /// Manual, 0..=100.
    pub manual: u8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.chorus`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chorus {
    /// Xover frequency, 0..=16, catalog `xoverf`.
    pub xoverf: u8,
    /// Low rate, 0..=100.
    pub low_rate: u8,
    /// Low depth, 0..=100.
    pub low_depth: u8,
    /// Low pre delay, 0..=80, catalog `low_predelay`.
    pub low_predelay: u8,
    /// Low level, 0..=100.
    pub low_level: u8,
    /// High rate, 0..=100.
    pub high_rate: u8,
    /// High depth, 0..=100.
    pub high_depth: u8,
    /// High pre delay, 0..=80, catalog `low_predelay`.
    pub high_predelay: u8,
    /// High level, 0..=100.
    pub high_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.ac_guitar_sim`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcGuitarSim {
    /// High, -50..=50.
    pub top: i8,
    /// Body, 0..=100.
    pub body: u8,
    /// Low, -50..=50.
    pub low: i8,
    /// Level, 0..=100.
    pub level: u8,
}

/// `mod.phaser_90e`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phaser90e {
    /// Script.
    pub script: bool,
    /// Speed, 0..=100.
    pub speed: u8,
}

/// `mod.flanger_117e`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flanger117e {
    /// Manual, 0..=100.
    pub manual: u8,
    /// Width, 0..=100.
    pub width: u8,
    /// Speed, 0..=100.
    pub speed: u8,
    /// Regen., 0..=100.
    pub regen: u8,
}

/// `mod.wah_95e`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wah95e {
    /// Pedal pos, 0..=100.
    pub pedal_pos: u8,
    /// Pedal min, 0..=100.
    pub pedal_min: u8,
    /// Pedal max, 0..=100.
    pub pedal_max: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.dc_30`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dc30 {
    /// Select, 0..=1, catalog `selector`.
    pub selector: u8,
    /// Input volume, 0..=100.
    pub input_volume: u8,
    /// Chorus intensity, 0..=100.
    pub chorus_intensity: u8,
    /// Echo repeat rate, 40..=600.
    pub echo_repeat_rate: u16,
    /// Echo intensisty, 0..=100.
    pub echo_intensity: u8,
    /// Echo volume, 0..=100.
    pub echo_volume: u8,
    /// Tone, 0..=100.
    pub tone: u8,
    /// Output, 0..=1, catalog `output`.
    pub output: u8,
}

/// `mod.heavy_octave`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeavyOctave {
    /// 1oct level, 0..=100.
    #[serde(rename = "1oct_level")]
    pub _1oct_level: u8,
    /// 2oct level, 0..=100.
    #[serde(rename = "2oct_level")]
    pub _2oct_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod.pedal_bend`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedalBend {
    /// Pitch, -24..=24.
    pub pitch_max: i8,
    /// Pedal pos, 0..=100.
    pub pedal_position: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
}

/// `mod`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxSlot {
    /// On.
    pub on: bool,
    /// Type, 0..=40, catalog `fx_type`.
    pub fx_type: u8,
    pub t_wah: TWah,
    pub auto_wah: AutoWah,
    pub pedal_wah: PedalWah,
    pub comp: Comp,
    pub limiter: Limiter,
    pub graphic_eq: GraphicEq,
    pub parametric_eq: ParametricEq,
    pub guitar_sim: GuitarSim,
    pub slow_gear: SlowGear,
    pub wave_synth: WaveSynth,
    pub octave: Octave,
    pub pitch_shifter: PitchShifter,
    pub harmonist: Harmonist,
    pub ac_processor: AcProcessor,
    pub phaser: Phaser,
    pub flanger: Flanger,
    pub tremolo: Tremolo,
    pub rotary: Rotary,
    pub uni_v: UniV,
    pub slicer: Slicer,
    pub vibrato: UniV,
    pub ring_mod: RingMod,
    pub humanizer: Humanizer,
    pub chorus: Chorus,
    pub ac_guitar_sim: AcGuitarSim,
    pub phaser_90e: Phaser90e,
    pub flanger_117e: Flanger117e,
    pub wah_95e: Wah95e,
    pub dc_30: Dc30,
    pub heavy_octave: HeavyOctave,
    pub pedal_bend: PedalBend,
}

/// `delay`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Delay {
    /// On.
    pub on: bool,
    /// Type, 0..=10, catalog `delay_type`.
    pub delay_type: u8,
    /// Time, 1..=2000 ms.
    pub time: u16,
    /// Feedback, 0..=100.
    pub feedback: u8,
    /// High cut, 0..=14, catalog `high_cut`.
    pub high_cut: u8,
    /// Effect level, 0..=120.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
    /// Tap time, 0..=100 %.
    pub taptime: u8,
    /// Mod rate, 0..=100.
    pub mod_rate: u8,
    /// Mod depth, 0..=100.
    pub mod_depth: u8,
    /// Range, 0..=1, catalog `vintage_lpf`.
    pub vintage_lpf: u8,
    /// Filter.
    pub vintage_filter: bool,
    /// Feedback phase, 0..=1, catalog `vintage_feedback_phase`.
    pub vintage_feedback_phase: u8,
    /// Delay phase, 0..=1, catalog `vintage_feedback_phase`.
    pub vintage_effect_phase: u8,
    /// Mod sw.
    pub vintage_mod_sw: bool,
}

/// `reverb`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reverb {
    /// On.
    pub on: bool,
    /// Type, 0..=6, catalog `reverb_type`.
    pub reverb_type: u8,
    /// Reverb time, 1..=100, catalog `reverb_time`.
    pub reverb_time: u8,
    /// Pre delay, 0..=500.
    pub predelay: u16,
    /// Low cut, 0..=17, catalog `low_cut`.
    pub reverb_low_cut: u8,
    /// High cut, 0..=14, catalog `high_cut`.
    pub high_cut: u8,
    /// Density, 0..=10.
    pub density: u8,
    /// Effect level, 0..=100.
    pub effect_level: u8,
    /// Direct mix, 0..=100.
    pub direct_mix: u8,
    /// Spring color, 0..=100.
    pub spring_color: u8,
}

/// `pedal_fx`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedalFx {
    /// On.
    pub on: bool,
    /// Type, 0..=2, catalog `pedal_fx_type`.
    pub pedal_fx_type: u8,
    /// Type, 0..=5, catalog `pedal_wah_type`.
    pub wah_type: u8,
    /// Pedal pos, 0..=100.
    pub wah_pedal_position: u8,
    /// Pedal min, 0..=100.
    pub wah_pedal_min: u8,
    /// Pedal max, 0..=100.
    pub wah_pedal_max: u8,
    /// Effect level, 0..=100.
    pub wah_effect_level: u8,
    /// Direct mix, 0..=100.
    pub wah_direct_mix: u8,
    /// Pitch, -24..=24.
    pub pedal_bend_pitch_max: i8,
    /// Pedal pos, 0..=100.
    pub pedal_bend_pedal_position: u8,
    /// Effect level, 0..=100.
    pub pedal_bend_effect_level: u8,
    /// Direct mix, 0..=100.
    pub pedal_bend_direct_mix: u8,
    /// Pedal pos, 0..=100.
    pub evh95_pos: u8,
    /// Pedal min, 0..=100.
    pub evh95_min: u8,
    /// Pedal max, 0..=100.
    pub evh95_max: u8,
    /// Effect level, 0..=100.
    pub evh95_e_level: u8,
    /// Direct mix, 0..=100.
    pub evh95_d_level: u8,
    /// Foot volume, 0..=100.
    pub foot_volume: u8,
}

/// `send_return`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendReturn {
    /// On.
    pub on: bool,
    /// Mode, 0..=1, catalog `send_return_mode`.
    pub send_return_mode: u8,
    /// Send level, 0..=100.
    pub send_level: u8,
    /// Return level, 0..=100.
    pub return_level: u8,
}

/// `noise_suppressor`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoiseSuppressor {
    /// On.
    pub on: bool,
    /// Threshold, 0..=100.
    pub threshold: u8,
    /// Release, 0..=100.
    pub release: u8,
}

/// `solo`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Solo {
    /// On.
    pub on: bool,
    /// Level, 0..=100.
    pub level: u8,
}

/// `contour`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contour {
    /// On.
    pub on: bool,
    /// Contour select, 0..=2.
    pub select: u8,
    /// Freq shift, -50..=50.
    pub freq_shift: i8,
}

/// `controls`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Controls {
    /// Fs2 function, 7..=7.
    pub fs2: u8,
    /// Exp pedal function, 0..=9, catalog `pedal_function`.
    pub exp_pedal: u8,
    /// GA-FC exp1function, 0..=9, catalog `pedal_function`.
    pub ga_fc_exp1: u8,
    /// GA-FC exp2function, 0..=9, catalog `pedal_function`.
    pub ga_fc_exp2: u8,
    /// GA-FC fs1function, 0..=9, catalog `ga_fc_function`.
    pub ga_fc_fs1: u8,
    /// GA-FC fs2function, 0..=9, catalog `ga_fc_function`.
    pub ga_fc_fs2: u8,
    /// GA-FC exp3 function, 0..=9, catalog `pedal_function`.
    pub ga_fc_exp3: u8,
    /// GA-FC ex exp1 function, 0..=9, catalog `pedal_function`.
    pub ga_fc_ex_exp1: u8,
    /// GA-FC ex exp2 function, 0..=9, catalog `pedal_function`.
    pub ga_fc_ex_exp2: u8,
    /// GA-FC ex exp3 function, 0..=9, catalog `pedal_function`.
    pub ga_fc_ex_exp3: u8,
    /// GA-FC fs3 function, 0..=9, catalog `ga_fc_function`.
    pub ga_fc_fs3: u8,
    /// GA-FC ex fs1 function, 0..=9, catalog `ga_fc_function`.
    pub ga_fc_ex_fs1: u8,
    /// GA-FC ex fs2 function, 0..=9, catalog `ga_fc_function`.
    pub ga_fc_ex_fs2: u8,
    /// GA-FC ex fs3function, 0..=9, catalog `ga_fc_function`.
    pub ga_fc_ex_fs3: u8,
    /// Fs1 tip function, 0..=2, catalog `fs1_function`.
    pub fs1_tip: u8,
    /// Fs1 ring function, 0..=2, catalog `fs1_function`.
    pub fs1_ring: u8,
}

/// `chain`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chain {
    /// Position, 0..=1, catalog `eq2_position`.
    pub eq2_position: u8,
    /// Chain, 0..=6, catalog `chain_pattern`.
    pub chain_pattern: u8,
    /// Position, 0..=1, catalog `send_return_position`.
    pub send_return_position: u8,
    /// Position, 0..=1, catalog `eq2_position`.
    pub eq_position: u8,
    /// Position, 0..=1, catalog `pedal_fx_position`.
    pub pedal_fx_position: u8,
}

/// `variations`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variations {
    /// Booster grn, 0..=25, catalog `booster_variation`.
    pub booster_green: u8,
    /// Booster red, 0..=25, catalog `booster_variation`.
    pub booster_red: u8,
    /// Booster ylw, 0..=25, catalog `booster_variation`.
    pub booster_yellow: u8,
    /// Mod grn, 0..=40, catalog `fx_variation`.
    pub mod_green: u8,
    /// Mod red, 0..=40, catalog `fx_variation`.
    pub mod_red: u8,
    /// Mod ylw, 0..=40, catalog `fx_variation`.
    pub mod_yellow: u8,
    /// FX grn, 0..=40, catalog `fx_variation`.
    pub fx_green: u8,
    /// FX red, 0..=40, catalog `fx_variation`.
    pub fx_red: u8,
    /// FX ylw, 0..=40, catalog `fx_variation`.
    pub fx_yellow: u8,
    /// Delay grn, 0..=10, catalog `delay_type`.
    pub delay_green: u8,
    /// Delay red, 0..=10, catalog `delay_type`.
    pub delay_red: u8,
    /// Delay ylw, 0..=10, catalog `delay_type`.
    pub delay_yellow: u8,
    /// Reverb grn, 0..=6, catalog `reverb_type`.
    pub reverb_green: u8,
    /// Reverb red, 0..=6, catalog `reverb_type`.
    pub reverb_red: u8,
    /// Reverb ylw, 0..=6, catalog `reverb_type`.
    pub reverb_yellow: u8,
    /// Delay2 grn, 0..=10, catalog `delay_type`.
    pub delay2_green: u8,
    /// Delay2 red, 0..=10, catalog `delay_type`.
    pub delay2_red: u8,
    /// Delay2 ylw, 0..=10, catalog `delay_type`.
    pub delay2_yellow: u8,
    /// Layer mode grn, 0..=2, catalog `layer_mode`.
    pub reverb_layer_green: u8,
    /// Layer mode red, 0..=2, catalog `layer_mode`.
    pub reverb_layer_red: u8,
    /// Layer mode ylw, 0..=2, catalog `layer_mode`.
    pub reverb_layer_yellow: u8,
    /// boost selected, 0..=2, catalog `variation`.
    pub boost_selected: u8,
    /// mod selected, 0..=2, catalog `variation`.
    pub mod_selected: u8,
    /// FX selected, 0..=2, catalog `variation`.
    pub fx_selected: u8,
    /// delay selected, 0..=2, catalog `variation`.
    pub delay_selected: u8,
    /// reverb selected, 0..=2, catalog `variation`.
    pub reverb_selected: u8,
}

/// `panel`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    /// Type, 0..=4, catalog `amp_type`.
    pub amp_type: u8,
    /// Gain, 0..=100.
    pub gain: u8,
    /// Volume, 0..=100.
    pub volume: u8,
    /// Bass, 0..=100.
    pub bass: u8,
    /// Middle, 0..=100.
    pub middle: u8,
    /// Treble, 0..=100.
    pub treble: u8,
    /// Presence, 0..=100.
    pub presence: u8,
    /// Booster, -1..=100.
    pub booster: i8,
    /// Mod, -1..=100.
    pub r#mod: i8,
    /// FX, -1..=100.
    pub fx: i8,
    /// Delay, -1..=100.
    pub delay: i8,
    /// Reverb, -1..=100.
    pub reverb: i8,
    /// Variation.
    pub amp_variation: bool,
    /// Booster, 0..=3, catalog `led`.
    pub booster_led: u8,
    /// Mod, 0..=3, catalog `led`.
    pub mod_led: u8,
    /// FX, 0..=3, catalog `led`.
    pub fx_led: u8,
    /// Delay, 0..=3, catalog `led`.
    pub delay_led: u8,
    /// Reverb, 0..=3, catalog `led`.
    pub reverb_led: u8,
}

/// `assign.knob`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnobAssign {
    /// Booster, 0..=7.
    pub booster: u8,
    /// Delay, 0..=8.
    pub delay: u8,
    /// Reverb, 0..=7.
    pub reverb: u8,
    /// Chorus, 0..=10.
    pub chorus: u8,
    /// Flanger, 0..=7.
    pub flanger: u8,
    /// Phaser, 0..=7.
    pub phaser: u8,
    /// Uni-v, 0..=3.
    pub uni_v: u8,
    /// Tremolo, 0..=4.
    pub tremolo: u8,
    /// Vibrato, 0..=3.
    pub vibrato: u8,
    /// Rotary, 0..=3.
    pub rotary: u8,
    /// Ring mod, 0..=3.
    pub ring_mod: u8,
    /// Slow gear, 0..=3.
    pub slow_gear: u8,
    /// Slicer, 0..=4.
    pub slicer: u8,
    /// Comp, 0..=4.
    pub comp: u8,
    /// Limiter, 0..=5.
    pub limiter: u8,
    /// T.wah, 0..=5.
    pub t_wah: u8,
    /// Auto wah, 0..=6.
    pub auto_wah: u8,
    /// Pedal wah, 0..=5.
    pub pedal_wah: u8,
    /// GEQ, 0..=11.
    pub geq: u8,
    /// PEQ, 0..=11.
    pub peq: u8,
    /// Guitar sim, 0..=4.
    pub guitar_sim: u8,
    /// Ac.guitar sim, 0..=4.
    pub ac_guitar_sim: u8,
    /// Ac.processor, 0..=6.
    pub ac_processor: u8,
    /// Wave synth, 0..=7.
    pub wave_synth: u8,
    /// Octave, 0..=2.
    pub octave: u8,
    /// Pitch shifter, 0..=10.
    pub pitch_shifter: u8,
    /// Harmonist, 0..=9.
    pub harmonist: u8,
    /// Humanizer, 0..=5.
    pub humanizer: u8,
    /// Phase 90e, 0..=1.
    pub evh_phaser: u8,
    /// Flanger 117e, 0..=4.
    pub evh_flanger: u8,
    /// Wah 95e, 0..=5.
    pub evh_wah: u8,
    /// Dc-30, 0..=6.
    pub dc30: u8,
    /// Heavy oct, 0..=3.
    pub heavy_oct: u8,
    /// Pedal bend, 0..=4.
    pub pedal_bend: u8,
}

/// `assign.exp_pedal_range`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedalRange {
    /// Booster min, 0..=127.
    pub booster_min: u8,
    /// Booster max, 0..=127.
    pub booster_max: u8,
    /// Delay min, 0..=2000.
    pub delay_min: u16,
    /// Delay max, 0..=2000.
    pub delay_max: u16,
    /// Reverb min, 0..=500.
    pub reverb_min: u16,
    /// Reverb max, 0..=500.
    pub reverb_max: u16,
    /// Chorus min, 0..=127.
    pub chorus_min: u8,
    /// Chorus max, 0..=127.
    pub chorus_max: u8,
    /// Flanger min, 0..=127.
    pub flanger_min: u8,
    /// Flanger max, 0..=127.
    pub flanger_max: u8,
    /// Phaser min, 0..=127.
    pub phaser_min: u8,
    /// Phaser max, 0..=127.
    pub phaser_max: u8,
    /// Uni-v min, 0..=127.
    pub uni_v_min: u8,
    /// Uni-v max, 0..=127.
    pub uni_v_max: u8,
    /// Tremolo min, 0..=127.
    pub tremolo_min: u8,
    /// Tremolo max, 0..=127.
    pub tremolo_max: u8,
    /// Vibrato min, 0..=127.
    pub vibrato_min: u8,
    /// Vibrato max, 0..=127.
    pub vibrato_max: u8,
    /// Rotary min, 0..=127.
    pub rotary_min: u8,
    /// Rotary max, 0..=127.
    pub rotary_max: u8,
    /// Ring mod min, 0..=127.
    pub ring_mod_min: u8,
    /// Ring mod max, 0..=127.
    pub ring_mod_max: u8,
    /// Slow gear min, 0..=127.
    pub slow_gear_min: u8,
    /// Slow gear max, 0..=127.
    pub slow_gear_max: u8,
    /// Slicer min, 0..=127.
    pub slicer_min: u8,
    /// Slicer max, 0..=127.
    pub slicer_max: u8,
    /// Comp min, 0..=127.
    pub comp_min: u8,
    /// Comp max, 0..=127.
    pub comp_max: u8,
    /// Limiter min, 0..=127.
    pub limiter_min: u8,
    /// Limiter max, 0..=127.
    pub limiter_max: u8,
    /// T.wah min, 0..=127.
    pub t_wah_min: u8,
    /// T.wah max, 0..=127.
    pub t_wah_max: u8,
    /// Auto wah min, 0..=127.
    pub auto_wah_min: u8,
    /// Auto wah max, 0..=127.
    pub auto_wah_max: u8,
    /// Pedal wah min, 0..=127.
    pub pedal_wah_min: u8,
    /// Pedal wah max, 0..=127.
    pub pedal_wah_max: u8,
    /// GEQ min, 0..=127.
    pub geq_min: u8,
    /// GEQ max, 0..=127.
    pub geq_max: u8,
    /// PEQ min, 0..=127.
    pub peq_min: u8,
    /// PEQ max, 0..=127.
    pub peq_max: u8,
    /// Guitar sim min, 0..=127.
    pub guitar_sim_min: u8,
    /// Guitar sim max, 0..=127.
    pub guitar_sim_max: u8,
    /// Ac.guitar sim min, 0..=127.
    pub ac_guitar_sim_min: u8,
    /// Ac.guitar sim max, 0..=127.
    pub ac_guitar_sim_max: u8,
    /// Ac.processor min, 0..=127.
    pub ac_processor_min: u8,
    /// Ac.processor max, 0..=127.
    pub ac_processor_max: u8,
    /// Wave synth min, 0..=127.
    pub wave_synth_min: u8,
    /// Wave synth max, 0..=127.
    pub wave_synth_max: u8,
    /// Octave min, 0..=127.
    pub octave_min: u8,
    /// Octave max, 0..=127.
    pub octave_max: u8,
    /// Pitch shifter min, 0..=300.
    pub pitch_shifter_min: u16,
    /// Pitch shifter max, 0..=300.
    pub pitch_shifter_max: u16,
    /// Harmonist min, 0..=300.
    pub harmonist_min: u16,
    /// Harmonist max, 0..=300.
    pub harmonist_max: u16,
    /// Humanizer min, 0..=127.
    pub humanizer_min: u8,
    /// Humanizer max, 0..=127.
    pub humanizer_max: u8,
    /// Phaser 90e min, 0..=127.
    pub evh_phaser_min: u8,
    /// Phaser 90e max, 0..=127.
    pub evh_phaser_max: u8,
    /// Flanger 117e min, 0..=127.
    pub evh_flanger_min: u8,
    /// Flanger 117e max, 0..=127.
    pub evh_flanger_max: u8,
    /// Wah 95e min, 0..=127.
    pub evh_wah_min: u8,
    /// Wah 95e max, 0..=127.
    pub evh_wah_max: u8,
    /// Dc-30 min, 0..=600.
    pub dc30_min: u16,
    /// Dc-30 max, 0..=600.
    pub dc30_max: u16,
    /// Heavy octave min, 0..=127.
    pub heavy_oct_min: u8,
    /// Heavy octave max, 0..=127.
    pub heavy_oct_max: u8,
    /// Min, 0..=127.
    pub pedal_bend_min: u8,
    /// Max, 0..=127.
    pub pedal_bend_max: u8,
}

/// `assign`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assign {
    pub knob: KnobAssign,
    pub exp_pedal: KnobAssign,
    pub exp_pedal_range: PedalRange,
    pub ga_fc_exp1: KnobAssign,
    pub ga_fc_exp1_range: PedalRange,
    pub ga_fc_exp2: KnobAssign,
    pub ga_fc_exp2_range: PedalRange,
    pub ga_fc_exp3: KnobAssign,
    pub ga_fc_exp3_range: PedalRange,
    pub ga_fc_ex_exp1: KnobAssign,
    pub ga_fc_ex_exp1_range: PedalRange,
    pub ga_fc_ex_exp2: KnobAssign,
    pub ga_fc_ex_exp2_range: PedalRange,
    pub ga_fc_ex_exp3: KnobAssign,
    pub ga_fc_ex_exp3_range: PedalRange,
}

/// `solo_eq`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoloEq {
    /// Solo eq position, 0..=1, catalog `eq2_position`.
    pub position: u8,
    /// On.
    pub on: bool,
    /// Solo eq low cut, 0..=17, catalog `low_cut`.
    pub solo_eq_low_cut: u8,
    /// Solo eq low gain, -24..=24 dB.
    pub low_gain: i8,
    /// Solo eq mid freq, 0..=27, catalog `eq_freq`.
    pub mid_freq: u8,
    /// Solo eq mid q, 0..=5, catalog `eq_q`.
    pub mid_q: u8,
    /// Solo eq mid gain, -24..=24 dB.
    pub mid_gain: i8,
    /// Solo eq high gain, -24..=24 dB.
    pub high_gain: i8,
    /// Solo eq high cut, 0..=14, catalog `high_cut`.
    pub high_cut: u8,
    /// Solo eq level, -24..=24 dB.
    pub level: i8,
}

/// `solo_delay`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoloDelay {
    /// On.
    pub on: bool,
    /// Solo delay carryover.
    pub carryover: bool,
    /// Time, 1..=2000.
    pub time: u16,
    /// Solo delay feedback, 0..=100.
    pub feedback: u8,
    /// Solo delay effect level, 0..=120.
    pub effect_level: u8,
    /// Solo delay direct level, 0..=100.
    pub direct_mix: u8,
    /// Solo delay filter, 0..=2, catalog `filter`.
    pub filter: u8,
    /// Solo delay high cut, 0..=14, catalog `high_cut`.
    pub high_cut: u8,
    /// Solo delay mod sw.
    pub mod_sw: bool,
    /// Solo delay mod rate, 0..=100.
    pub mod_rate: u8,
    /// Solo delay mod depth, 0..=100.
    pub mod_depth: u8,
}

/// `contour_1`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContourSetting {
    /// Contour type, 0..=3, catalog `contour_type`.
    pub contour_type: u8,
    /// Freq shift, -50..=50.
    pub freq_shift: i8,
}

/// Bytes of each block that no named parameter covers (padding and
/// parameters BTS does not name), as hex. Kept so a dump re-encodes
/// byte-exact; an empty string writes BTS's initial values.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PatchReserved {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub patch_0: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fx_1: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fx_2: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub delay_1: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub delay_2: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub patch_1: String,
}

/// `root`.
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    /// Patch name.
    pub name: String,
    pub booster: Booster,
    pub amp: Amp,
    pub eq: Eq,
    pub eq2: Eq,
    pub r#mod: FxSlot,
    pub fx: FxSlot,
    pub delay: Delay,
    pub delay2: Delay,
    pub reverb: Reverb,
    pub pedal_fx: PedalFx,
    pub send_return: SendReturn,
    pub noise_suppressor: NoiseSuppressor,
    /// Master key, 0..=11, catalog `master_key`.
    pub master_key: u8,
    pub solo: Solo,
    pub contour: Contour,
    pub controls: Controls,
    pub chain: Chain,
    pub variations: Variations,
    pub panel: Panel,
    pub assign: Assign,
    pub solo_eq: SoloEq,
    pub solo_delay: SoloDelay,
    pub contour_1: ContourSetting,
    pub contour_2: ContourSetting,
    pub contour_3: ContourSetting,
    #[serde(default)]
    pub reserved: PatchReserved,
}


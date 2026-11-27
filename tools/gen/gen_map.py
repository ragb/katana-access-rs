r"""Generate katana-core's parameter tables and document types from BOSS TONE
STUDIO for KATANA MkII (BTS).

BOSS publishes no SysEx implementation for the Katana. BTS's own address map
(`address_map.js`) gives every parameter's address, encoding, display offset
and range; its layout (`export/layout.div` + `export/item.json`, read by
`btsnames.py`) gives value names and display formats. This script turns both
into Rust so the codec never carries a hand-typed offset, range or name:

    py tools/gen/btsnames.py reference/bts-ui/html > reference/names.json
    py tools/gen/gen_map.py reference/bts-ui/html/js/config/address_map.js \
        reference/names.json katana-core/src/mk2

writes `katana-core/src/mk2/map.rs` (layouts, blocks, bindings, catalogs) and
`katana-core/src/mk2/doc.rs` (the serde document types).

BTS is Roland's code: it is extracted locally (reference/extract_bts_ui.py)
and never committed. The generated Rust is.

The document shape (which parameter lands at which path) is the SPEC below;
it is the only hand-written part. Every named parameter must be claimed by a
rule (the script fails otherwise). Bytes no rule claims, padding included, are
kept per block as `reserved` so a dump re-encodes byte-exact.
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
import btsmap  # noqa: E402

# --------------------------------------------------------------------------
# Document spec
# --------------------------------------------------------------------------

# Global field renames applied after prefix stripping.
RENAME = {
    "sw": "on",
    "d_level": "direct_mix",
    "direct_level": "direct_mix",
    "e_level": "effect_level",
    "hicut": "high_cut",
    "lowcut": "low_cut",
}

FX_TYPES = [
    ("EVH_PHASER", "phaser_90e"),
    ("EVH_FLANGER", "flanger_117e"),
    ("EVH_WAH", "wah_95e"),
    ("HEAVY_OCTAVE", "heavy_octave"),
    ("PEDAL_BEND", "pedal_bend"),
    ("TWAH", "t_wah"),
    ("AWAH", "auto_wah"),
    ("SUBWAH", "pedal_wah"),
    ("ADCOMP", "comp"),
    ("LIMITER", "limiter"),
    ("GEQ", "graphic_eq"),
    ("PEQ", "parametric_eq"),
    ("GTRSIM", "guitar_sim"),
    ("SLOWGEAR", "slow_gear"),
    ("WAVESYN", "wave_synth"),
    ("OCTAVE", "octave"),
    ("PITCHSHIFT", "pitch_shifter"),
    ("HARMONIST", "harmonist"),
    ("ACPROCESS", "ac_processor"),
    ("PHASER", "phaser"),
    ("FLANGER", "flanger"),
    ("TREMOLO", "tremolo"),
    ("ROTARY", "rotary"),
    ("UNI_V", "uni_v"),
    ("SLICER", "slicer"),
    ("VIBRATO", "vibrato"),
    ("RINGMOD", "ring_mod"),
    ("HUMANIZER", "humanizer"),
    ("2x2CHORUS", "chorus"),
    ("ACSIM", "ac_guitar_sim"),
    ("DC30", "dc_30"),
]

# Display order of the FX sub-groups (BTS's MOD/FX type list order).
FX_GROUP_LABELS = {
    "t_wah": "T.Wah", "auto_wah": "Auto wah", "pedal_wah": "Pedal wah", "comp": "Comp",
    "limiter": "Limiter", "graphic_eq": "Graphic EQ", "parametric_eq": "Parametric EQ",
    "guitar_sim": "Guitar sim", "slow_gear": "Slow gear", "wave_synth": "Wave synth",
    "octave": "Octave", "pitch_shifter": "Pitch shifter", "harmonist": "Harmonist",
    "ac_processor": "Acoustic processor", "phaser": "Phaser", "flanger": "Flanger",
    "tremolo": "Tremolo", "rotary": "Rotary", "uni_v": "Uni-V", "slicer": "Slicer",
    "vibrato": "Vibrato", "ring_mod": "Ring mod", "humanizer": "Humanizer",
    "chorus": "Chorus", "ac_guitar_sim": "Acoustic guitar sim", "phaser_90e": "Phase 90E",
    "flanger_117e": "Flanger 117E", "wah_95e": "Wah 95E", "dc_30": "DC-30",
    "heavy_octave": "Heavy octave", "pedal_bend": "Pedal bend",
}


def fx_rules(slot):
    rules = [("PRM_FX1_SW", f"{slot}.on"), ("PRM_FX1_FXTYPE", f"{slot}.fx_type")]
    for tok, name in FX_TYPES:
        rules.append((f"PRM_FX1_{tok}_", f"{slot}.{name}."))
    return rules


# A rule is (PRM prefix or full id, path). A path ending in "." is a group:
# the field name is the id with the prefix stripped. Otherwise it is the
# full field path. Rules are tried in order; the first match wins.
SPEC = {
    "setup": {
        "Info": [("PRM_SYS_PATCH_SEL", "channel")],
    },
    "system": {
        "System": [
            ("PRM_SYS_USB_", "usb."),
            ("PRM_SYS_EQ_POSITION", "global_eq.location"),
            ("PRM_SYS_EQ_", "global_eq."),
            ("PRM_SYS_LINE_OUT_MODE", "line_out.air_feel"),
            ("PRM_SYS_EXPAND_MODE", "expand_mode"),
            ("PRM_SYS_PWR_CAB_EQ_", "power_amp_in.cab_eq_"),
        ],
        "SysEqSel": [("PRM_SYS_GLOBAL_EQ_SELECT", "tone_shape_select")],
        "SysPwrAdj": [("PRM_SYS_HALF_POWER_ADJUST_EDITOR", "power_control")],
        "SysEq(1)": [("PRM_SYS_EQ_GRN_POSITION", "tone_shape_1.location"), ("PRM_SYS_EQ_GRN_", "tone_shape_1.")],
        "SysEq(2)": [("PRM_SYS_EQ_GRN_POSITION", "tone_shape_2.location"), ("PRM_SYS_EQ_GRN_", "tone_shape_2.")],
        "SysEq(3)": [("PRM_SYS_EQ_GRN_POSITION", "tone_shape_3.location"), ("PRM_SYS_EQ_GRN_", "tone_shape_3.")],
        "LineoutCustom": [
            ("PRM_SYS_LINEOUT_CUSTOM_SW", "line_out.custom"),
            ("PRM_SYS_LINEOUT_CUSTOM_SELECT", "line_out.custom_select"),
        ],
        "LineoutCustomSetting(1)": [("PRM_SYS_LINEOUT_M1_", "line_out.custom_1.")],
        "LineoutCustomSetting(2)": [("PRM_SYS_LINEOUT_M1_", "line_out.custom_2.")],
        "GafcSetting": [("PRM_SYS_GAFC_FUNC_", "ga_fc.")],
        "Midi": [
            ("PRM_SYS_MIDI_RX_CH", "midi.rx_channel"),
            ("PRM_SYS_MIDI_CC_", "midi.cc_"),
            ("PRM_SYS_MIDI_PC_", "midi.pc_"),
        ],
    },
    "patch": {
        "PatchName": [("PRM_PATCH_NAME0", "name")],
        "Patch_0": [
            ("PRM_ODDS_TYPE", "booster.booster_type"),
            ("PRM_ODDS_", "booster."),
            ("PRM_PREAMP_A_TYPE", "amp.preamp_type"),
            ("PRM_PREAMP_A_", "amp."),
            ("PRM_EQ_", "eq."),
        ],
        "Eq(2)": [("PRM_EQ_", "eq2.")],
        "Fx(1)": fx_rules("mod"),
        "Fx(2)": fx_rules("fx"),
        "Delay(1)": [
            ("PRM_DLY_TYPE", "delay.delay_type"),
            ("PRM_DLY_COMMON_DLY_TIME", "delay.time"),
            ("PRM_DLY_COMMON_", "delay."),
            ("PRM_DLY_PAN_", "delay."),
            ("PRM_DLY_", "delay."),
        ],
        "Delay(2)": [
            ("PRM_DLY_TYPE", "delay2.delay_type"),
            ("PRM_DLY_COMMON_DLY_TIME", "delay2.time"),
            ("PRM_DLY_COMMON_", "delay2."),
            ("PRM_DLY_PAN_", "delay2."),
            ("PRM_DLY_", "delay2."),
        ],
        "Patch_1": [
            ("PRM_REVERB_TYPE", "reverb.reverb_type"),
            ("PRM_REVERB_", "reverb."),
            ("PRM_PEDAL_FX_TYPE", "pedal_fx.pedal_fx_type"),
            ("PRM_PEDAL_FX_", "pedal_fx."),
            ("PRM_FOOT_VOLUME_VOL_LEVEL", "pedal_fx.foot_volume"),
            ("PRM_SEND_RETURN_", "send_return."),
            ("PRM_NS1_", "noise_suppressor."),
            ("PRM_MASTER_KEY", "master_key"),
            ("PRM_SOLO_", "solo."),
            ("PRM_CONTOUR_SW", "contour.on"),
            ("PRM_CONTOUR_SELECT", "contour.select"),
            ("PRM_CONTOUR_FREQ_SHIFT", "contour.freq_shift"),
            ("PRM_FS_FUNCTION_FS2", "controls.fs2"),
            ("PRM_POSITION_EQ2", "chain.eq2_position"),
        ],
        "Patch_2": [
            ("PRM_CHAIN_PTN", "chain.pattern"),
            ("PRM_POSITION_SEND_RETURN", "chain.send_return_position"),
            ("PRM_POSITION_EQ", "chain.eq_position"),
            ("PRM_POSITION_PEDAL_FX", "chain.pedal_fx_position"),
        ] + [
            (f"PRM_FXBOX_ASGN_{s}_{c}", f"variations.{s.lower()}_{cn}")
            for s in ("BOOSTER", "MOD", "FX", "DELAY", "REVERB", "DELAY2")
            for c, cn in (("G", "green"), ("R", "red"), ("Y", "yellow"))
        ] + [
            (f"PRM_FXBOX_DLYREV_LAYER_{c}", f"variations.reverb_layer_{cn}")
            for c, cn in (("G", "green"), ("R", "red"), ("Y", "yellow"))
        ] + [
            (f"PRM_FXBOX_SEL_{s}", f"variations.{s.lower()}_selected")
            for s in ("BOOST", "MOD", "FX", "DELAY", "REVERB")
        ] + [
            ("PRM_PEDAL_FUNCTION_EXP_PEDAL", "controls.exp_pedal"),
            ("PRM_PEDAL_FUNCTION_GAFC_EXP1", "controls.ga_fc_exp1"),
            ("PRM_PEDAL_FUNCTION_GAFC_EXP2", "controls.ga_fc_exp2"),
            ("PRM_FS_FUNCTION_GAFC_FS1", "controls.ga_fc_fs1"),
            ("PRM_FS_FUNCTION_GAFC_FS2", "controls.ga_fc_fs2"),
            ("PRM_CABINET_RESONANCE", "amp.cabinet_resonance"),
        ],
        "Status": [
            ("PRM_KNOB_POS_TYPE", "panel.amp_type"),
            ("PRM_KNOB_POS_BOOST", "panel.booster"),
            ("PRM_KNOB_POS_", "panel."),
            ("PRM_LED_STATE_VARI", "panel.amp_variation"),
            ("PRM_LED_STATE_BOOST", "panel.booster_led"),
            ("PRM_LED_STATE_MOD", "panel.mod_led"),
            ("PRM_LED_STATE_FX", "panel.fx_led"),
            ("PRM_LED_STATE_DELAY", "panel.delay_led"),
            ("PRM_LED_STATE_REVERB", "panel.reverb_led"),
        ],
        "KnobAsgn": [("PRM_KNOB_ASSIGN_", "assign.knob.")],
        "ExpPedalAsgn": [("PRM_KNOB_ASSIGN_", "assign.exp_pedal.")],
        "ExpPedalAsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.exp_pedal_range.")],
        "GafcExp1Asgn": [("PRM_KNOB_ASSIGN_", "assign.ga_fc_exp1.")],
        "GafcExp1AsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.ga_fc_exp1_range.")],
        "GafcExp2Asgn": [("PRM_KNOB_ASSIGN_", "assign.ga_fc_exp2.")],
        "GafcExp2AsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.ga_fc_exp2_range.")],
        "GafcExp3Asgn": [("PRM_KNOB_ASSIGN_", "assign.ga_fc_exp3.")],
        "GafcExp3AsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.ga_fc_exp3_range.")],
        "GafcExExp1Asgn": [("PRM_KNOB_ASSIGN_", "assign.ga_fc_ex_exp1.")],
        "GafcExExp1AsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.ga_fc_ex_exp1_range.")],
        "GafcExExp2Asgn": [("PRM_KNOB_ASSIGN_", "assign.ga_fc_ex_exp2.")],
        "GafcExExp2AsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.ga_fc_ex_exp2_range.")],
        "GafcExExp3Asgn": [("PRM_KNOB_ASSIGN_", "assign.ga_fc_ex_exp3.")],
        "GafcExExp3AsgnMinMax": [("PRM_EXP_PEDAL_ASSIGN_", "assign.ga_fc_ex_exp3_range.")],
        "CtrlAsgn": [
            ("PRM_PEDAL_FUNCTION_GAFC_EXP3", "controls.ga_fc_exp3"),
            ("PRM_PEDAL_FUNCTION_GAFC_EX_EXP1", "controls.ga_fc_ex_exp1"),
            ("PRM_PEDAL_FUNCTION_GAFC_EX_EXP2", "controls.ga_fc_ex_exp2"),
            ("PRM_PEDAL_FUNCTION_GAFC_EX_EXP3", "controls.ga_fc_ex_exp3"),
            ("PRM_FS_FUNCTION_GAFC_FS3", "controls.ga_fc_fs3"),
            ("PRM_FS_FUNCTION_GAFC_EX_FS1", "controls.ga_fc_ex_fs1"),
            ("PRM_FS_FUNCTION_GAFC_EX_FS2", "controls.ga_fc_ex_fs2"),
            ("PRM_FS_FUNCTION_GAFC_EX_FS3", "controls.ga_fc_ex_fs3"),
        ],
        "FsAsgn": [
            ("PRM_FS_FUNCTION_FS1_TIP", "controls.fs1_tip"),
            ("PRM_FS_FUNCTION_FS1_RING", "controls.fs1_ring"),
        ],
        "Patch_Mk2V2": [
            ("PRM_POSITION_SOLO_EQ", "solo_eq.position"),
            ("PRM_SOLO_EQ_", "solo_eq."),
            ("PRM_SOLO_DELAY_", "solo_delay."),
        ],
        "Contour(1)": [("PRM_CONTOUR1_TYPE", "contour_1.contour_type"), ("PRM_CONTOUR1_", "contour_1.")],
        "Contour(2)": [("PRM_CONTOUR1_TYPE", "contour_2.contour_type"), ("PRM_CONTOUR1_", "contour_2.")],
        "Contour(3)": [("PRM_CONTOUR1_TYPE", "contour_3.contour_type"), ("PRM_CONTOUR1_", "contour_3.")],
    },
}

# Group labels (by path) for the editor and spoken change descriptions.
GROUP_LABELS = {
    "usb": "USB", "global_eq": "Global EQ", "line_out": "Line out",
    "line_out.custom_1": "Line out custom 1", "line_out.custom_2": "Line out custom 2",
    "power_amp_in": "Power amp in", "tone_shape_1": "Tone shape green",
    "tone_shape_2": "Tone shape red", "tone_shape_3": "Tone shape yellow",
    "ga_fc": "GA-FC", "midi": "MIDI",
    "booster": "Booster", "amp": "Amp", "eq": "EQ", "eq2": "EQ 2", "mod": "MOD", "fx": "FX",
    "delay": "Delay", "delay2": "Delay 2", "reverb": "Reverb", "pedal_fx": "Pedal FX",
    "send_return": "Send/return", "noise_suppressor": "Noise suppressor", "solo": "Solo",
    "contour": "Contour", "controls": "Controls", "chain": "Chain",
    "variations": "Variations", "panel": "Panel", "assign": "Assign",
    "solo_eq": "Solo EQ", "solo_delay": "Solo delay",
    "contour_1": "Contour 1", "contour_2": "Contour 2", "contour_3": "Contour 3",
}

# Shared struct names for repeated shapes, by the first path that uses them.
STRUCT_NAMES = {
    "": None,  # area roots are named by AREA_STRUCT
    "mod": "FxSlot",
    "delay": "Delay",
    "eq": "Eq",
    "tone_shape_1": "ToneShape",
    "line_out.custom_1": "LineOutCustomMic",
    "assign.knob": "KnobAssign",
    "assign.exp_pedal_range": "PedalRange",
    "contour_1": "ContourSetting",
    "reserved": None,
}
AREA_STRUCT = {"setup": "Setup", "system": "System", "patch": "Patch"}

# Bytes the amp keeps for itself: never in the document, never written. The
# fill is what a whole-block export (a .tsl liveset) carries there.
# Patch_1 +0x40..0x53, inside BTS padding: a permutation of 0-19 the amp
# rewrites on every stored-patch write (session 1); the fill is the table every
# factory channel held.
AMP_OWNED = {
    ("patch", "Patch_1"): [(0x40, [0x11, 0x0B, 0x0F, 0x05, 0x06, 0x02, 0x0D, 0x0C, 0x04, 0x01,
                                   0x07, 0x08, 0x09, 0x12, 0x00, 0x03, 0x0A, 0x13, 0x0E, 0x10])],
}

# Catalog names for value lists, by the first field path that uses them.
CATALOG_NAMES = {
    "channel": "channel",
    "booster.booster_type": "booster_type",
    "mod.fx_type": "fx_type",
    "delay.delay_type": "delay_type",
    "reverb.reverb_type": "reverb_type",
    "pedal_fx.pedal_fx_type": "pedal_fx_type",
    "global_eq.peq_low_cut": "low_cut",
    "global_eq.peq_high_cut": "high_cut",
    "global_eq.peq_lowmid_freq": "eq_freq",
    "global_eq.peq_lowmid_q": "eq_q",
    "global_eq.location": "eq_location",
    "usb.out_lev": "usb_level",
    "variations.booster_green": "booster_variation",
    "variations.mod_green": "fx_variation",
    "variations.boost_selected": "variation",
    "panel.booster_led": "led",
    "chain.pattern": "chain",
    "controls.exp_pedal": "pedal_function",
    "controls.fs1_tip": "fs1_function",
    "controls.ga_fc_fs1": "fs_function",
    "midi.rx_channel": "midi_channel",
    "midi.cc_boost_sw": "cc_number",
    "midi.pc_panel": "pc_number",
    "amp.cabinet_resonance": "cabinet_resonance",
    "variations.reverb_layer_green": "layer_mode",
    "ga_fc.sw1": "ga_fc_function",
    "mod.pedal_wah.type": "wah_type",
    "panel.amp_type": "amp_type",
    "amp.preamp_type": "preamp_type",
}

# Value names BTS shows elsewhere than on the parameter's own control (the
# panel AMP TYPE knob's labels, the variation colours).
EXTRA_NAMES = {
    ("patch", "Status", 0x00): {0: "ACOUSTIC", 1: "CLEAN", 2: "CRUNCH", 3: "LEAD", 4: "BROWN"},
    # The internal preamp type has no names in BTS. Community source:
    # Colin Willcocks' Katana MkII FxFloorBoard (GPL), midi.xml "PREAMP: Type"
    # (names are facts, not code), cross-checked with VController_v3's
    # MD_KTN.ino. Values 25-27 are named nowhere; 28-32 are the panel types'
    # variations.
    ("patch", "Patch_0", 0x11): {
        0: "NATURAL CLEAN", 1: "ACOUSTIC", 2: "COMBO CRUNCH", 3: "STACK CRUNCH",
        4: "HIGAIN STACK", 5: "POWER DRIVE", 6: "EXTREME LEAD", 7: "CORE METAL",
        8: "CLEAN", 9: "CLEAN TWIN", 10: "PRO CRUNCH", 11: "CRUNCH", 12: "DELUXE CRUNCH",
        13: "VO DRIVE", 14: "VO LEAD", 15: "MATCH DRIVE", 16: "BG LEAD", 17: "BG DRIVE",
        18: "MS-1959 I", 19: "MS-1959 I+II", 20: "R-FIER VINTAGE", 21: "R-FIER MODERN",
        22: "T-AMP LEAD", 23: "BROWN", 24: "LEAD", 28: "ACOUSTIC VARIATION",
        29: "CLEAN VARIATION", 30: "CRUNCH VARIATION", 31: "LEAD VARIATION", 32: "BROWN VARIATION",
    },
}
COLOR_NAMES = {0: "GREEN", 1: "RED", 2: "YELLOW"}
LED_NAMES = {0: "OFF", 1: "GREEN", 2: "RED", 3: "YELLOW"}

# --------------------------------------------------------------------------


def die(msg):
    sys.exit(f"gen_map: {msg}")


def snake(s):
    s = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", s) if not s.isupper() else s
    s = re.sub(r"[^0-9A-Za-z]+", "_", s).strip("_").lower()
    return RENAME.get(s, s)


def camel(path):
    return "".join(w.capitalize() for w in re.split(r"[._]", path) if w)


def rust_str(s):
    return json.dumps(s, ensure_ascii=True)


# Labels where BTS's display name says less than the field does.
LABELS = {"on": "On", "solo_sw": "Solo", "channel": "Channel", "custom": "Custom",
          "booster_type": "Type", "fx_type": "Type", "delay_type": "Type", "reverb_type": "Type",
          "pedal_fx_type": "Type", "preamp_type": "Preamp type", "time": "Time"}


def label_of(name, field):
    """Spoken label: BTS's display name, else the field name."""
    if field in LABELS:
        return LABELS[field]
    n = name.strip() or field.replace("_", " ")
    n = n.replace("_", " ")
    n = re.sub(r"\s+", " ", n)
    if n.isupper() or not any(c.islower() for c in n):
        n = n.lower()
        n = n[0].upper() + n[1:]
    for a, b in (("Eq", "EQ"), ("Peq", "PEQ"), ("Geq", "GEQ"), ("Fx", "FX"), ("fx", "FX"),
                 ("Gafc", "GA-FC"), ("gafc", "GA-FC"), ("Cc", "CC"), ("Pc", "PC"),
                 ("Ns", "NS"), ("Usb", "USB"), ("usb", "USB"), ("khz", "kHz"), ("hz", "Hz"),
                 ("Hr1", "HR1"), ("Hr2", "HR2"), ("Ps1", "PS1"), ("Ps2", "PS2"), ("Midi", "MIDI")):
        n = re.sub(rf"\b{a}\b", b, n)
    return n


def eval_format(fmt, v):
    """Evaluate one of BTS's stringer format expressions for value v."""
    f = fmt.strip()
    if f == "value + 1":
        return str(v + 1)
    if f == "(value * 2) + '%'":
        return f"{v * 2}%"
    if f == "(value/10) + ((value%10)? '':'.0') + 's'":
        return f"{v / 10:g}" + ("" if v % 10 else ".0") + "s"
    if f == "(value < 0)? 'OFF' : value":
        return "OFF" if v < 0 else str(v)
    m = re.fullmatch(r"value \+ '([^']*)'", f)
    if m:
        return f"{v}{m.group(1)}"
    die(f"unknown format {fmt!r}")


def unit_of(fmt):
    m = re.fullmatch(r"value \+ '\s*([^']*)'", (fmt or "").strip())
    return m.group(1).strip() if m else None


class Area:
    def __init__(self, key, blocks):
        self.key = key
        self.blocks = blocks  # list of (block name, abs wire addr (or rel), layout var)
        self.binds = []


def main():
    map_js, names_json, out_dir = sys.argv[1], sys.argv[2], sys.argv[3]
    src = open(map_js, encoding="utf-8").read()
    layouts = btsmap.parse(src)
    names = json.load(open(names_json, encoding="utf-8"))

    def children(var):
        return [it for it in layouts[var] if isinstance(it, tuple)]

    system_children = children("System")
    patch_children = children("Patch")
    areas = {
        "setup": [(n, o, v) for o, v, n in system_children if n == "Info"],
        "system": [(n, o, v) for o, v, n in system_children if n != "Info"],
        "patch": [(n, o, v) for o, v, n in patch_children],
    }
    # Absolute wire addresses: system blocks sit at 00 xx xx xx; patch blocks
    # are relative to the patch base (temporary 60 00 00 00, stored 10 0n 00 00).

    used_layouts = []
    for blocks in areas.values():
        for _, _, var in blocks:
            if var not in used_layouts:
                used_layouts.append(var)

    def params(var):
        return [p for p in layouts[var] if isinstance(p, dict)]

    def layout_len(var):
        ps = params(var)
        return ps[-1]["off"] + ps[-1]["n"]

    # ---- bindings ----
    all_binds = {}
    for akey, blocks in areas.items():
        binds = []
        spec = SPEC[akey]
        for bi, (bname, off, var) in enumerate(blocks):
            rules = spec.get(bname)
            if rules is None:
                die(f"{akey}: no rules for block {bname}")
            for pi, p in enumerate(params(var)):
                if p["enc"] == "PAD" or not p["prm"]:
                    continue
                prm = p["prm"]
                path = None
                for pre, target in rules:
                    if target.endswith("."):
                        if prm.startswith(pre):
                            path = target + snake(prm[len(pre):])
                            break
                    elif prm == pre or (prm.startswith(pre) and pre.endswith("_")):
                        path = target + (snake(prm[len(pre):]) if pre.endswith("_") and prm != pre else "")
                        break
                if path is None:
                    die(f"{akey}: {bname} {prm} matched no rule")
                binds.append(dict(path=path, block=bi, pi=pi, p=p, bname=bname, var=var))
        # unique paths
        seen = {}
        for b in binds:
            if b["path"] in seen:
                die(f"{akey}: duplicate path {b['path']} ({seen[b['path']]} / {b['p']['prm']})")
            seen[b["path"]] = b["p"]["prm"]
        all_binds[akey] = binds

    # ---- types ----
    for binds in all_binds.values():
        for b in binds:
            p = b["p"]
            if p["enc"] == "TEXT":
                b["ty"] = "Text"
            elif (p["min"], p["max"]) == (0, 1) and (b["path"].endswith(".on") or b["path"].split(".")[-1] in ("custom",)
                                                     or p["prm"].endswith("_SW") or p["prm"].endswith("_SW_")):
                b["ty"] = "Bool"
            elif p["min"] < 0:
                b["ty"] = "I8" if p["min"] >= -128 and p["max"] <= 127 else "I16"
            else:
                b["ty"] = "U8" if p["max"] <= 255 else "U16"

    # ---- names, catalogs and units ----
    def name_entries(akey, bname, var, off):
        root = {"patch": "Temporary"}.get(akey, "System")
        out = []
        # the block itself, then any other block with the same layout
        cands = [bname] + [n for n, _, v in areas[akey] if v == var and n != bname]
        for n in cands:
            out += names.get(f"{root}%{n}%{off}", [])
            if out:
                break
        return out

    for akey, binds in all_binds.items():
        for b in binds:
            p = b["p"]
            b["values"] = None
            b["unit"] = None
            if b["ty"] in ("Text", "Bool"):
                continue
            values = None
            ents = name_entries(akey, b["bname"], b["var"], p["off"])
            for e in ents:
                vs = {int(k): v for k, v in e.get("values", {}).items() if v.strip()}
                if len(vs) >= 2 and (values is None or sum(map(len, vs.values())) > sum(map(len, values.values()))):
                    values = vs
            if values is None:
                for e in ents:
                    if e.get("list") and len(e["list"]) >= 2:
                        lo = e.get("min", p["min"])
                        values = {lo + i: n for i, n in enumerate(e["list"]) if p["min"] <= lo + i <= p["max"]}
                        break
            if values is None:
                for e in ents:
                    if e.get("format"):
                        u = unit_of(e["format"])
                        if u:
                            b["unit"] = u
                        elif p["max"] - p["min"] <= 256:
                            values = {v: eval_format(e["format"], v) for v in range(p["min"], p["max"] + 1)}
                        break
            extra = EXTRA_NAMES.get((akey, b["bname"], p["off"]))
            if extra:
                values = extra
            if values is None and b["path"].startswith("variations.") and b["path"].endswith("_selected"):
                values = COLOR_NAMES
            if values is None and b["path"].startswith("panel.") and b["path"].endswith("_led"):
                values = LED_NAMES
            if values == {0: "OFF", 1: "ON"} or b["path"] == "panel.amp_variation":
                b["ty"] = "Bool"
                values = None
            b["values"] = values
            if b["unit"] is None and values is None and p["min"] < 0 and (
                    re.search(r"(^|\.)(eq|eq2|global_eq|tone_shape_\d|solo_eq|graphic_eq|parametric_eq)\.", b["path"])):
                b["unit"] = "dB"

    def content(b):
        return None if b["values"] is None else tuple(sorted(b["values"].items()))

    def kind(group):
        g = re.sub(r"_?\d+$", "", group)
        return {"global_eq": "eq", "mod": "fx"}.get(g, g)

    # Resolver keys: a leaf key must mean one value list (or none) everywhere,
    # since the kit resolves names by the last path segment. Clashing keys get
    # their group's kind as a prefix (instance numbers dropped, so repeated
    # groups keep one shape).
    for _ in range(4):
        by_key = {}
        for binds in all_binds.values():
            for b in binds:
                by_key.setdefault(b["path"].split(".")[-1], set()).add(content(b))
        bad = {k for k, cs in by_key.items() if len(cs) > 1 and any(c is not None for c in cs)}
        if not bad:
            break
        for binds in all_binds.values():
            for b in binds:
                parts = b["path"].split(".")
                if parts[-1] in bad and b["values"] is not None and len(parts) > 1:
                    parts[-1] = f"{kind(parts[-2])}_{parts[-1]}"
                    b["path"] = ".".join(parts)
    else:
        die(f"catalog key collisions remain: {bad}")

    catalogs = []  # list of (name, {value: label})
    cat_by_content = {}
    for binds in all_binds.values():
        for b in binds:
            b["catalog"] = None
            if b["values"] is None:
                continue
            key = content(b)
            if key not in cat_by_content:
                name = CATALOG_NAMES.get(b["path"]) or b["path"].split(".")[-1]
                base, i = name, 2
                while any(c[0] == name for c in catalogs):
                    name = f"{base}_{i}"
                    i += 1
                catalogs.append((name, dict(key)))
                cat_by_content[key] = name
            b["catalog"] = cat_by_content[key]

    # ---- reserved bytes per block ----
    reserved = {}
    for akey, blocks in areas.items():
        for bi, (bname, off, var) in enumerate(blocks):
            claimed = set()
            for b in all_binds[akey]:
                if b["block"] == bi:
                    claimed.update(range(b["p"]["off"], b["p"]["off"] + b["p"]["n"]))
            n = layout_len(var)
            init = [0] * n
            for p in params(var):
                if p["enc"] in ("PAD", "TEXT"):
                    continue
                raw = (p["init"] if p["init"] is not None else 0) + p["ofs"]
                w = p["n"]
                for i in range(w):
                    if p["enc"] == "I14":
                        init[p["off"] + i] = (raw >> (7 * (w - 1 - i))) & 0x7F
                    elif p["enc"] == "I7":
                        init[p["off"]] = raw & 0x7F
                    else:
                        init[p["off"] + i] = (raw >> (4 * (w - 1 - i))) & 0x0F
            for o, fill in AMP_OWNED.get((akey, bname), []):
                claimed.update(range(o, o + len(fill)))
            offs = [i for i in range(n) if i not in claimed]
            reserved[(akey, bi)] = (offs, [init[i] for i in offs])

    # ---- emit map.rs ----
    L = []
    w = L.append
    w("//! KATANA MkII parameter tables, **generated** by `tools/gen/gen_map.py` from")
    w("//! BOSS TONE STUDIO for KATANA MkII (`address_map.js` and its layout).")
    w("//! Do not edit by hand: regenerate instead.")
    w("")
    w("#![allow(dead_code)]")
    w("#![cfg_attr(rustfmt, rustfmt_skip)]")
    w("")
    w("use crate::codec::{Bind, Block, Catalog, Enc, Layout, P, Ty};")
    w("")
    w("/// Parameter layouts, one per `prm_prop_*` table in BTS's address map. Offsets")
    w("/// are byte offsets inside a block; `init` is BTS's initial display value.")
    w("pub mod layout {")
    w("    use super::*;")
    enc_rs = {"I7": "Enc::I7", "I14": "Enc::I14", "N2": "Enc::N2", "N4": "Enc::N4"}
    for var in used_layouts:
        cname = var.replace("prm_prop_", "").upper()
        ps = []
        for p in params(var):
            if p["enc"] == "PAD":
                continue
            enc = f"Enc::Text({p['n']})" if p["enc"] == "TEXT" else enc_rs[p["enc"]]
            init = 0 if p["init"] is None else p["init"]
            ps.append(f"        P {{ id: {rust_str(p['prm'] or '')}, name: {rust_str(p['name'])}, off: {p['off']}, "
                      f"enc: {enc}, ofs: {p['ofs']}, min: {p['min']}, max: {p['max']}, init: {init} }},")
        w(f"    /// `{var}`, {layout_len(var)} bytes.")
        w(f"    pub static {cname}: Layout = Layout {{ name: {rust_str(var)}, len: {layout_len(var)}, params: &[")
        L.extend(ps)
        w("    ] };")
    w("}")
    w("")
    for akey, blocks in areas.items():
        w(f"/// Leaf blocks of the `{akey}` area, in BTS's address order. Patch block")
        w("/// addresses are offsets from the patch base; the others are absolute.")
        w(f"pub static {akey.upper()}_BLOCKS: &[Block] = &[")
        for bi, (bname, off, var) in enumerate(blocks):
            offs, init = reserved[(akey, bi)]
            wire = btsmap.unpack(off)
            owned = ", ".join(f"({o}, &[{', '.join(f'0x{x:02X}' for x in fill)}])"
                              for o, fill in AMP_OWNED.get((akey, bname), []))
            w(f"    Block {{ name: {rust_str(bname)}, key: {rust_str(snake(bname))}, addr: 0x{wire:08X}, "
              f"layout: &layout::{var.replace('prm_prop_', '').upper()}, "
              f"reserved: &[{', '.join(map(str, offs))}], reserved_init: &[{', '.join(map(str, init))}], "
              f"owned: &[{owned}] }},")
        w("];")
        w("")
    for akey, binds in all_binds.items():
        w(f"/// Every named parameter of the `{akey}` area: its document path, block and")
        w("/// layout parameter, value type, value catalog and unit.")
        w(f"pub static {akey.upper()}_BINDS: &[Bind] = &[")
        for b in binds:
            group = b["path"].rsplit(".", 1)[0] if "." in b["path"] else ""
            leaf = b["path"].rsplit(".", 1)[-1]
            glabel = group_label(group)
            w(f"    Bind {{ path: {rust_str(b['path'])}, block: {b['block']}, param: {param_index(params(b['var']), b['p'])}, "
              f"ty: Ty::{b['ty']}, catalog: {opt(b['catalog'])}, unit: {opt(b['unit'])}, "
              f"label: {rust_str(label_of(b['p']['name'], leaf))}, group: {rust_str(glabel)} }},")
        w("];")
        w("")
    # MOD/FX type value -> parameter group. BTS's type list and the per-type
    # sub-blocks are in the same order; check each pairing by name.
    fx_cat = next(v for n, v in catalogs if n == "fx_type")
    groups = []
    for b in all_binds["patch"]:
        parts = b["path"].split(".")
        if parts[0] == "mod" and len(parts) == 3 and parts[1] not in groups:
            groups.append(parts[1])
    pairs = list(zip(sorted(fx_cat), groups))
    if len(fx_cat) != len(groups):
        die(f"{len(fx_cat)} FX types but {len(groups)} FX groups")
    norm = lambda t: re.sub(r"[^a-z0-9]", "", t.lower().replace("acoustic", "ac").replace("processor", "process"))
    for v, g in pairs:
        a, b2 = norm(fx_cat[v]), norm(FX_GROUP_LABELS[g])
        if not (a.startswith(b2[:4]) or b2.startswith(a[:4])):
            die(f"FX type {v} {fx_cat[v]!r} does not look like group {g}")
    w("/// MOD/FX type value -> the group holding that type's parameters.")
    w("pub static FX_TYPE_GROUPS: &[(i64, &str)] = &[")
    for v, g in pairs:
        w(f"    ({v}, {rust_str(g)}),")
    w("];")
    w("")
    w("/// Value names, from BTS's selectors and display strings.")
    w("pub static CATALOGS: &[Catalog] = &[")
    for name, values in catalogs:
        ents = ", ".join(f"({k}, {rust_str(v)})" for k, v in values.items())
        w(f"    Catalog {{ name: {rust_str(name)}, entries: &[{ents}] }},")
    w("];")
    os.makedirs(out_dir, exist_ok=True)
    open(os.path.join(out_dir, "map.rs"), "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")

    # ---- emit doc.rs ----
    D = []
    d = D.append
    d("//! KATANA MkII document types, **generated** by `tools/gen/gen_map.py`.")
    d("//! Do not edit by hand: regenerate instead.")
    d("//!")
    d("//! These types define the YAML/JSON shape (serde), its JSON Schema and its")
    d("//! TypeScript types. Bytes are handled table-driven by [`crate::codec`] from")
    d("//! the bindings in [`super::map`]; the types only validate a document.")
    d("")
    d("#![allow(clippy::struct_excessive_bools)]")
    d("#![cfg_attr(rustfmt, rustfmt_skip)]")
    d("")
    d("use serde::{Deserialize, Serialize};")
    d("")
    rust_ty = {"Bool": "bool", "U8": "u8", "I8": "i8", "U16": "u16", "I16": "i16", "Text": "String"}
    structs = {}  # signature -> name
    emitted = []

    def tree_of(binds):
        root = {}
        for b in binds:
            node = root
            parts = b["path"].split(".")
            for part in parts[:-1]:
                node = node.setdefault(part, {})
            node[parts[-1]] = b
        return root

    def struct_for(path, node):
        fields = []
        for k, v in node.items():
            if isinstance(v, dict) and "path" not in v:
                t = struct_for(f"{path}.{k}" if path else k, v)
                fields.append((k, t, None))
            else:
                fields.append((k, rust_ty[v["ty"]], v))
        sig = tuple((k, t) for k, t, _ in fields)
        if sig in structs:
            return structs[sig]
        name = STRUCT_NAMES.get(path) or camel(path[4:] if path.startswith("mod.") else path)
        if name in structs.values():
            name = camel(path)
        structs[sig] = name
        emitted.append((name, path, fields))
        return name

    for akey, binds in all_binds.items():
        tree = tree_of(binds)
        tree["reserved"] = None
        fields = []
        for k, v in tree.items():
            if k == "reserved":
                continue
            if isinstance(v, dict) and "path" not in v:
                fields.append((k, struct_for(k, v), None))
            else:
                fields.append((k, rust_ty[v["ty"]], v))
        rname = f"{AREA_STRUCT[akey]}Reserved"
        emitted.append((rname, f"{akey}.reserved", [
            (snake(bn), "String", "reserved") for bi, (bn, _, _) in enumerate(areas[akey]) if reserved[(akey, bi)][0]]))
        fields.append(("reserved", rname, "reserved_root"))
        emitted.append((AREA_STRUCT[akey], "", fields))

    derive = [
        '#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]',
        '#[cfg_attr(feature = "tsify", tsify(into_wasm_abi, from_wasm_abi))]',
        '#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]',
        '#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]',
        "#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]",
        "#[serde(deny_unknown_fields)]",
    ]
    for name, path, fields in emitted:
        if name.endswith("Reserved"):
            d("/// Bytes of each block that no named parameter covers (padding and")
            d("/// parameters BTS does not name), as hex. Kept so a dump re-encodes")
            d("/// byte-exact; an empty string writes BTS's initial values.")
            L2 = derive[:-1] + ["#[serde(deny_unknown_fields, default)]"]
            for a in L2:
                d(a.replace("PartialEq, Eq, Serialize", "PartialEq, Eq, Default, Serialize"))
        else:
            d(f"/// `{path or 'root'}`.")
            for a in derive:
                d(a)
        d(f"pub struct {name} {{")
        for k, t, b in fields:
            if isinstance(b, dict):
                p = b["p"]
                doc = label_of(p["name"], k)
                rng = "" if b["ty"] in ("Text", "Bool") else f", {p['min']}..={p['max']}"
                cat = f", catalog `{b['catalog']}`" if b["catalog"] else ""
                unit = f" {b['unit']}" if b["unit"] else ""
                d(f"    /// {doc}{rng}{unit}{cat}.")
            if b == "reserved_root":
                d("    #[serde(default)]")
            if b == "reserved":
                d('    #[serde(default, skip_serializing_if = "String::is_empty")]')
            ident = f"r#{k}" if k in ("type", "mod", "move", "ref", "use") else (f"_{k}" if k[0].isdigit() else k)
            if ident.startswith("_") and not k.startswith("_"):
                d(f"    #[serde(rename = {rust_str(k)})]")
            d(f"    pub {ident}: {t},")
        d("}")
        d("")
    open(os.path.join(out_dir, "doc.rs"), "w", encoding="utf-8", newline="\n").write("\n".join(D) + "\n")

    # ---- emit the probe's map (tools/explore/katana_map.json) ----
    probe = {"source": "generated by tools/gen/gen_map.py from BTS for KATANA MkII", "areas": {}}
    for akey, blocks in areas.items():
        probe["areas"][akey] = {
            "blocks": [{"name": bn, "addr": f"{btsmap.unpack(off):08X}", "len": layout_len(var)}
                       for bn, off, var in blocks],
            "params": [{"path": b["path"], "block": b["block"], "off": b["p"]["off"], "enc": b["p"]["enc"],
                        "n": b["p"]["n"], "ofs": b["p"]["ofs"], "catalog": b["catalog"]}
                       for b in all_binds[akey]],
        }
    probe["catalogs"] = {n: {str(k): v for k, v in vals.items()} for n, vals in catalogs}
    explore = os.path.join(os.path.dirname(os.path.abspath(out_dir)), "..", "..", "tools", "explore")
    with open(os.path.join(explore, "katana_map.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(probe, f, indent=0)

    n_binds = sum(len(b) for b in all_binds.values())
    print(f"{len(used_layouts)} layouts, {n_binds} bindings, {len(catalogs)} catalogs, {len(emitted)} structs",
          file=sys.stderr)


def group_label(group):
    if not group:
        return ""
    if group in GROUP_LABELS:
        return GROUP_LABELS[group]
    parts = group.split(".")
    if len(parts) == 2 and parts[0] in ("mod", "fx"):
        return f"{GROUP_LABELS[parts[0]]} {FX_GROUP_LABELS.get(parts[1], parts[1])}"
    if parts[0] == "assign":
        return "Assign " + parts[1].replace("_", " ").replace("ga fc", "GA-FC").replace("exp", "EXP")
    return label_of("", group.replace(".", " "))


def param_index(ps, p):
    return [q for q in ps if q["enc"] != "PAD"].index(p)


def opt(s):
    return "None" if s is None else f"Some({rust_str(s)})"


if __name__ == "__main__":
    main()

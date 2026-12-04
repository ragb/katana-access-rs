//! Help text for the KATANA MkII parameters and for the effect / amp type
//! names, paraphrased from BOSS's manuals: the "BOSS TONE STUDIO for KATANA
//! MkII" parameter guide (effect parameter list) and the KATANA MkII owner's
//! manual. The editor shows it next to each control, so it says only what the
//! label, range, unit and value names don't.
//!
//! Lookups go through a canonical key: MOD and FX share the per-type tables
//! (`fx.chorus.low_rate` reads `mod.chorus.low_rate`), Delay 2 reads Delay,
//! EQ 2 / the parametric and graphic EQ types / the global EQ / the tone
//! shapes read one set of EQ texts, and the numbered tables (contours, line
//! out customs, assigns, EQ bands, harmonist user scale notes) read one entry.
//!
//! `// unsure:` marks text that goes beyond what the manuals say outright.
//! Parameters the manuals don't describe have no entry (see the coverage
//! test).

/// Help for the parameter at `path` in `area` (`setup`, `system`, `patch`).
pub fn param_help(area: &str, path: &str) -> Option<&'static str> {
    let key = resolve(&base_key(area, path)?);
    lookup(PARAMS, &key).or_else(|| fallback(&key))
}

/// What value `value` of catalog `catalog` is: the effect, amp or mode it
/// selects. Only the type-like catalogs have entries.
pub fn value_help(catalog: &str, value: u8) -> Option<&'static str> {
    let cat = CATALOG_ALIASES
        .iter()
        .find(|(from, _)| *from == catalog)
        .map_or(catalog, |(_, to)| *to);
    VALUES
        .iter()
        .find(|(c, v, _)| *c == cat && *v == value)
        .map(|(_, _, text)| *text)
}

fn lookup(table: &[(&str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, t)| *t)
}

/// Prefix rewrites: tables that share another table's texts.
const PREFIXES: &[(&str, &str)] = &[
    ("fx.", "mod."),
    ("delay2.", "delay."),
    ("eq2.", "eq."),
    ("contour_1.", "contour_n."),
    ("contour_2.", "contour_n."),
    ("contour_3.", "contour_n."),
    ("tone_shape_1.", "global_eq."),
    ("tone_shape_2.", "global_eq."),
    ("tone_shape_3.", "global_eq."),
    ("line_out.custom_1.", "line_out.custom_n."),
    ("line_out.custom_2.", "line_out.custom_n."),
    ("global_eq.peq_", "eq."),
    ("global_eq.geq_", "eq.geq_"),
    ("mod.parametric_eq.", "eq."),
];

/// Numbered leaves that share one text: the digits are dropped.
const NUMBERED: &[&str] = &["geq_band", "band", "v1_harm_", "v2_harm_"];

/// The key a binding's help is looked up under, before [`ALIASES`]; `None`
/// for the panel status and padding, which have no help.
fn base_key(area: &str, path: &str) -> Option<String> {
    if !matches!(area, "setup" | "system" | "patch")
        || path.starts_with("panel.")
        || path.contains("reserved")
    {
        return None;
    }
    let mut p = path.to_string();
    for (from, to) in PREFIXES {
        if let Some(rest) = p.strip_prefix(from) {
            p = format!("{to}{rest}");
        }
    }
    // assign.<control>.<effect> and assign.<control>_range.<effect>_min|max.
    if let Some(rest) = p.strip_prefix("assign.") {
        let (ctrl, leaf) = rest.split_once('.')?;
        return Some(if ctrl.ends_with("_range") {
            let end = leaf.rsplit('_').next()?;
            format!("assign.range.{end}")
        } else if ctrl == "knob" {
            "assign.knob".into()
        } else {
            "assign.pedal".into()
        });
    }
    let (head, leaf) = p.rsplit_once('.').unwrap_or(("", p.as_str()));
    let stem = leaf.trim_end_matches(|c: char| c.is_ascii_digit());
    if stem.len() < leaf.len() && NUMBERED.contains(&stem) {
        p = format!("{head}.{stem}");
    }
    Some(p)
}

fn resolve(key: &str) -> String {
    lookup(ALIASES, key).unwrap_or(key).to_string()
}

/// Whole-key aliases, applied after [`base_key`]: parameters whose help is
/// another's.
const ALIASES: &[(&str, &str)] = &[
    // EQs: graphic EQ type, low cuts named per block, solo EQ, global EQ.
    ("mod.graphic_eq.band", "eq.geq_band"),
    ("mod.graphic_eq.level", "eq.geq_level"),
    ("eq.parametric_eq_low_cut", "eq.eq_low_cut"),
    ("eq.low_cut", "eq.eq_low_cut"),
    ("global_eq.tone_shape_type", "global_eq.eq_type"),
    ("solo_eq.solo_eq_low_cut", "eq.eq_low_cut"),
    ("solo_eq.low_gain", "eq.low_gain"),
    ("solo_eq.high_gain", "eq.high_gain"),
    ("solo_eq.high_cut", "eq.high_cut"),
    ("solo_eq.level", "eq.level"),
    // MOD/FX types sharing texts.
    ("mod.auto_wah.auto_wah_mode", "mod.t_wah.t_wah_mode"),
    ("mod.auto_wah.freq", "mod.t_wah.freq"),
    ("mod.auto_wah.peak", "mod.t_wah.peak"),
    ("mod.limiter.attack", "mod.comp.attack"),
    ("mod.wah_95e.pedal_pos", "mod.pedal_wah.pdlpos"),
    ("mod.wah_95e.pedal_min", "mod.pedal_wah.min"),
    ("mod.wah_95e.pedal_max", "mod.pedal_wah.max"),
    ("mod.flanger.rate", "mod.phaser.rate"),
    ("mod.flanger.depth", "mod.phaser.depth"),
    ("mod.flanger.manual", "mod.phaser.manual"),
    ("mod.flanger.resonance", "mod.phaser.resonance"),
    ("mod.flanger_117e.manual", "mod.phaser.manual"),
    ("mod.harmonist.voice", "mod.pitch_shifter.voice"),
    ("mod.harmonist.predelay1", "mod.pitch_shifter.predelay1"),
    ("mod.harmonist.predelay2", "mod.pitch_shifter.predelay2"),
    ("mod.heavy_octave.1oct_level", "mod.octave.level"),
    // Pedal FX: the same wah, bend and Wah 95E as the MOD/FX types.
    ("pedal_fx.wah_type", "mod.pedal_wah.pedal_wah_type"),
    ("pedal_fx.wah_pedal_position", "mod.pedal_wah.pdlpos"),
    ("pedal_fx.wah_pedal_min", "mod.pedal_wah.min"),
    ("pedal_fx.wah_pedal_max", "mod.pedal_wah.max"),
    ("pedal_fx.wah_effect_level", "mod.pedal_wah.effect_level"),
    ("pedal_fx.wah_direct_mix", "mod.pedal_wah.direct_mix"),
    ("pedal_fx.pedal_bend_pitch_max", "mod.pedal_bend.pitch_max"),
    (
        "pedal_fx.pedal_bend_pedal_position",
        "mod.pedal_bend.pedal_position",
    ),
    (
        "pedal_fx.pedal_bend_effect_level",
        "mod.pedal_wah.effect_level",
    ),
    ("pedal_fx.pedal_bend_direct_mix", "mod.pedal_wah.direct_mix"),
    ("pedal_fx.evh95_pos", "mod.pedal_wah.pdlpos"),
    ("pedal_fx.evh95_min", "mod.pedal_wah.min"),
    ("pedal_fx.evh95_max", "mod.pedal_wah.max"),
    ("pedal_fx.evh95_e_level", "mod.pedal_wah.effect_level"),
    ("pedal_fx.evh95_d_level", "mod.pedal_wah.direct_mix"),
    // Solo delay: the delay's own parameters.
    ("solo_delay.time", "delay.time"),
    ("solo_delay.feedback", "delay.feedback"),
    ("solo_delay.high_cut", "delay.high_cut"),
    ("solo_delay.effect_level", "delay.effect_level"),
    ("solo_delay.direct_mix", "delay.direct_mix"),
    // The variation slots per colour.
    ("variations.booster_red", "variations.booster_green"),
    ("variations.booster_yellow", "variations.booster_green"),
    ("variations.mod_red", "variations.mod_green"),
    ("variations.mod_yellow", "variations.mod_green"),
    ("variations.fx_red", "variations.fx_green"),
    ("variations.fx_yellow", "variations.fx_green"),
    ("variations.delay_red", "variations.delay_green"),
    ("variations.delay_yellow", "variations.delay_green"),
    ("variations.reverb_red", "variations.reverb_green"),
    ("variations.reverb_yellow", "variations.reverb_green"),
    ("variations.delay2_red", "variations.delay2_green"),
    ("variations.delay2_yellow", "variations.delay2_green"),
    (
        "variations.reverb_layer_red",
        "variations.reverb_layer_green",
    ),
    (
        "variations.reverb_layer_yellow",
        "variations.reverb_layer_green",
    ),
];

/// Leaf texts for parameters every effect has, when no entry is more
/// specific.
fn fallback(key: &str) -> Option<&'static str> {
    let (head, leaf) = key.rsplit_once('.')?;
    match leaf {
        "on" => Some("Turns this effect on or off."),
        _ if !head.starts_with("mod.") => None,
        "effect_level" => Some(EFFECT_LEVEL),
        "direct_mix" => Some(DIRECT_MIX),
        "level" => Some("Volume of the effect."),
        _ => None,
    }
}

const EFFECT_LEVEL: &str = "Volume of the effect sound.";
const DIRECT_MIX: &str = "Volume of the direct (unprocessed) sound mixed with the effect.";
const LOW_CUT: &str = "Cuts the frequencies below this point. FLAT turns the low cut off.";
const HIGH_CUT: &str = "Cuts the frequencies above this point. FLAT turns the high cut off.";
const EQ_TYPE: &str = "The kind of equalizer: a four-band parametric EQ, or a ten-band \
     graphic EQ modelled on the BOSS GE-10.";
const PEDAL_POS: &str = "The pedal position. Meant to be moved by an expression pedal \
     (or another controller) assigned to it.";

/// Parameter help by canonical key.
const PARAMS: &[(&str, &str)] = &[
    // === setup ===
    (
        "channel",
        "The tone setting in use. PANEL plays the current knob positions; the others recall \
         the channels stored in banks A and B.",
    ),
    // === system ===
    (
        "global_eq.on",
        "Turns the global EQ on or off. The global EQ shapes the sound of the whole amp, \
         whichever patch is selected.",
    ),
    ("global_eq.eq_type", EQ_TYPE),
    // unsure: the manual explains INPUT and OUTPUT only, not LINE OUT and SP OUT.
    (
        "global_eq.location",
        "Where the global EQ sits: INPUT places it before the effect chain, OUTPUT after it.",
    ),
    // unsure: the manuals say there are three global EQ settings (green, red,
    // orange) to switch between; the order 0 green, 1 red, 2 yellow follows
    // the tone shape labels.
    (
        "tone_shape_select",
        "Which of the three stored global EQ settings is in use: 0 green, 1 red, 2 yellow.",
    ),
    (
        "power_control",
        "Artist models only: sets the output of the POWER CONTROL switch's half-power (50 W) \
         position.",
    ),
    (
        "line_out.air_feel",
        "Miking character of the line out sound when no custom setting is used: REC is a \
         distant-mic sound for recording, LIVE a close-mic sound for stage, BLEND a mix of both.",
    ),
    (
        "line_out.custom",
        "Uses one of your two custom line out settings (M1 or M2) instead of the air feel type.",
    ),
    (
        "line_out.custom_select",
        "Which custom line out setting is used when Custom is on.",
    ),
    // unsure: the manuals only say custom line out settings exist; the mic
    // texts follow the parameter names.
    (
        "line_out.custom_n.mic_type",
        "The microphone model simulated in front of the speaker for this custom line out setting.",
    ),
    (
        "line_out.custom_n.mic_distance",
        "How far the simulated microphone is from the speaker.",
    ),
    (
        "line_out.custom_n.mic_position",
        "How far the simulated microphone is moved from the centre of the speaker.",
    ),
    (
        "midi.rx_channel",
        "The MIDI channel the amp receives on (MIDI IN jack, HEAD and Artist models).",
    ),
    (
        "midi.cc_boost_sw",
        "MIDI Control Change number that turns the booster on (values 64 to 127) or off \
         (0 to 63).",
    ),
    (
        "midi.cc_mod_sw",
        "MIDI Control Change number that turns MOD on (values 64 to 127) or off (0 to 63).",
    ),
    (
        "midi.cc_fx_sw",
        "MIDI Control Change number that turns FX on (values 64 to 127) or off (0 to 63).",
    ),
    (
        "midi.cc_delay_sw",
        "MIDI Control Change number that turns the delay on (values 64 to 127) or off (0 to 63).",
    ),
    (
        "midi.cc_reverb_sw",
        "MIDI Control Change number that turns the reverb on (values 64 to 127) or off (0 to 63).",
    ),
    (
        "midi.cc_xlp_sw",
        "MIDI Control Change number that turns the effect loop (send/return) on (values 64 to \
         127) or off (0 to 63).",
    ),
    (
        "midi.cc_exppedal",
        "MIDI Control Change number that works like the expression pedal.",
    ),
    (
        "midi.cc_gafcexp1",
        "MIDI Control Change number that works like GA-FC expression pedal 1.",
    ),
    (
        "midi.cc_gafcexp2",
        "MIDI Control Change number that works like GA-FC expression pedal 2.",
    ),
    (
        "midi.cc_gafcexp3",
        "MIDI Control Change number that works like GA-FC expression pedal 3.",
    ),
    (
        "midi.cc_gafcexexp1",
        "MIDI Control Change number that works like GA-FC EX expression pedal 1.",
    ),
    (
        "midi.cc_gafcexexp2",
        "MIDI Control Change number that works like GA-FC EX expression pedal 2.",
    ),
    (
        "midi.cc_gafcexexp3",
        "MIDI Control Change number that works like GA-FC EX expression pedal 3.",
    ),
    (
        "midi.cc_gafcfs1",
        "MIDI Control Change number that works like GA-FC footswitch 1.",
    ),
    (
        "midi.cc_gafcfs2",
        "MIDI Control Change number that works like GA-FC footswitch 2.",
    ),
    (
        "midi.cc_gafcfs3",
        "MIDI Control Change number that works like GA-FC footswitch 3.",
    ),
    (
        "midi.cc_gafcexfs1",
        "MIDI Control Change number that works like GA-FC EX footswitch 1.",
    ),
    (
        "midi.cc_gafcexfs2",
        "MIDI Control Change number that works like GA-FC EX footswitch 2.",
    ),
    (
        "midi.cc_gafcexfs3",
        "MIDI Control Change number that works like GA-FC EX footswitch 3.",
    ),
    (
        "midi.pc_panel",
        "MIDI Program Change number that selects PANEL.",
    ),
    (
        "midi.pc_a1",
        "MIDI Program Change number that selects bank A, channel 1.",
    ),
    (
        "midi.pc_a2",
        "MIDI Program Change number that selects bank A, channel 2.",
    ),
    (
        "midi.pc_a3",
        "MIDI Program Change number that selects bank A, channel 3.",
    ),
    (
        "midi.pc_a4",
        "MIDI Program Change number that selects bank A, channel 4.",
    ),
    (
        "midi.pc_b1",
        "MIDI Program Change number that selects bank B, channel 1.",
    ),
    (
        "midi.pc_b2",
        "MIDI Program Change number that selects bank B, channel 2.",
    ),
    (
        "midi.pc_b3",
        "MIDI Program Change number that selects bank B, channel 3.",
    ),
    (
        "midi.pc_b4",
        "MIDI Program Change number that selects bank B, channel 4.",
    ),
    // === patch: booster, amp ===
    ("name", "The patch name."),
    (
        "booster.booster_type",
        "The booster, overdrive, distortion or fuzz type.",
    ),
    ("booster.drive", "Amount of distortion."),
    (
        "booster.bottom",
        "Low end: turning it down cuts the lows, turning it up boosts them.",
    ),
    ("booster.tone", "Tone of the booster."),
    (
        "booster.solo_sw",
        "Switches the booster to a tone suited to solos.",
    ),
    ("booster.solo_level", "Booster volume while Solo is on."),
    ("booster.effect_level", "Volume of the booster sound."),
    ("booster.direct_mix", DIRECT_MIX),
    // unsure: BOSS documents only the five panel amp types, not every value.
    (
        "amp.preamp_type",
        "The amp type (preamp model). The panel's AMP TYPE knob and VARIATION button set it.",
    ),
    ("amp.gain", "Preamp gain: the amount of distortion."),
    ("amp.bass", "Level of the low frequencies."),
    ("amp.middle", "Level of the middle frequencies."),
    ("amp.treble", "Level of the high frequencies."),
    (
        "amp.presence",
        "Adds sparkle to the upper mids and highs, for better definition. The KATANA-50 models \
         have no PRESENCE knob.",
    ),
    // unsure: taken to be the panel's VOLUME knob.
    (
        "amp.level",
        "The amp's volume for this patch, like the panel VOLUME knob.",
    ),
    (
        "amp.cabinet_resonance",
        "Resonance of the speaker cabinet. The panel switch is on the 100/212, HEAD and Artist \
         models.",
    ),
    // === EQ (EQ, EQ 2, parametric/graphic EQ types, solo EQ, global EQ) ===
    ("eq.on", "Turns this equalizer on or off."),
    ("eq.eq_type", EQ_TYPE),
    ("eq.eq_low_cut", LOW_CUT),
    ("eq.low_gain", "Boost or cut of the low frequencies."),
    ("eq.lowmid_freq", "Centre frequency of the low-mid band."),
    (
        "eq.lowmid_q",
        "Width of the low-mid band: higher values affect a narrower range.",
    ),
    ("eq.lowmid_gain", "Boost or cut of the low-mid band."),
    ("eq.highmid_freq", "Centre frequency of the high-mid band."),
    (
        "eq.highmid_q",
        "Width of the high-mid band: higher values affect a narrower range.",
    ),
    ("eq.highmid_gain", "Boost or cut of the high-mid band."),
    ("eq.high_gain", "Boost or cut of the high frequencies."),
    ("eq.high_cut", HIGH_CUT),
    ("eq.level", "Overall volume after the equalizer."),
    (
        "eq.geq_band",
        "Boost or cut of the band around this frequency.",
    ),
    (
        "eq.geq_level",
        "Overall volume after the graphic equalizer.",
    ),
    (
        "chain.eq_position",
        "Places EQ 1 before the amp (AMP IN) or after it (AMP OUT) in the effect chain.",
    ),
    (
        "chain.eq2_position",
        "Places EQ 2 before the amp (AMP IN) or after it (AMP OUT) in the effect chain.",
    ),
    // === chain ===
    // unsure: the manuals only say an effect chain was added in 2.0.
    (
        "chain.chain_pattern",
        "The order the effects are connected in, chosen from preset chain patterns.",
    ),
    (
        "chain.send_return_position",
        "Where the effect loop (SEND/RETURN jacks) sits in the chain: after the amp, or after \
         the reverb.",
    ),
    // unsure: not in the manuals; follows the value names.
    (
        "chain.pedal_fx_position",
        "Where the pedal effect sits in the chain: at the input, or after the amp.",
    ),
    // === MOD / FX ===
    (
        "mod.fx_type",
        "The effect type for this slot. MOD and FX offer the same effects and may use the same \
         one.",
    ),
    (
        "mod.t_wah.t_wah_mode",
        "Filter of the wah: LPF (low pass) works over a wide frequency range, BPF (band pass) \
         over a narrow one.",
    ),
    (
        "mod.t_wah.polarity",
        "Direction the filter moves as you play: DOWN lowers its frequency, UP raises it.",
    ),
    (
        "mod.t_wah.sens",
        "How strongly your playing moves the filter. Higher values emphasise the wah more; at 0 \
         picking strength has no effect.",
    ),
    ("mod.t_wah.freq", "Centre frequency of the wah."),
    (
        "mod.t_wah.peak",
        "How strongly the area around the centre frequency is emphasised. 50 gives a standard \
         wah; higher is stronger.",
    ),
    ("mod.auto_wah.rate", "Speed of the automatic sweep."),
    ("mod.auto_wah.depth", "Depth of the sweep."),
    ("mod.pedal_wah.pedal_wah_type", "The wah model."),
    ("mod.pedal_wah.pdlpos", PEDAL_POS),
    ("mod.pedal_wah.effect_level", EFFECT_LEVEL),
    ("mod.pedal_wah.direct_mix", DIRECT_MIX),
    (
        "mod.pedal_wah.min",
        "The tone with the expression pedal's heel down.",
    ),
    (
        "mod.pedal_wah.max",
        "The tone with the expression pedal's toe down.",
    ),
    ("mod.comp.comp_type", "The compressor model."),
    (
        "mod.comp.sustain",
        "How long quiet notes are boosted: higher values give longer sustain.",
    ),
    (
        "mod.comp.attack",
        "Strength of the pick attack: higher values give a sharper, more defined attack.",
    ),
    ("mod.comp.tone", "Tone of the compressed sound."),
    ("mod.limiter.limiter_type", "The limiter model."),
    (
        "mod.limiter.threshold",
        "Level above which limiting starts. Set it to suit your guitar's output.",
    ),
    (
        "mod.limiter.ratio",
        "Compression ratio applied to the signal above the threshold.",
    ),
    ("mod.limiter.release", "Release time of the limiter."),
    (
        "mod.guitar_sim.guitar_sim_type",
        "Which pickup or body to simulate, for example single coil to humbucker.",
    ),
    ("mod.guitar_sim.low", "Low-frequency tone."),
    ("mod.guitar_sim.high", "High-frequency tone."),
    (
        "mod.guitar_sim.body",
        "Body sound, for the hollow and acoustic types only. Lower values sound more like a \
         piezo pickup.",
    ),
    (
        "mod.slow_gear.sens",
        "How hard you must pick for the swell. Low values need strong picking; high values \
         react even to soft picking.",
    ),
    (
        "mod.slow_gear.risetime",
        "How long the volume takes to swell to full after you pick.",
    ),
    (
        "mod.wave_synth.wave",
        "The waveform the synth sound is built on: sawtooth or square.",
    ),
    (
        "mod.wave_synth.cutoff",
        "Filter cutoff: the frequency where the synth sound's harmonics are cut.",
    ),
    (
        "mod.wave_synth.resonance",
        "Filter resonance: higher values give a stronger synth colour.",
    ),
    (
        "mod.wave_synth.flt_sens",
        "How much the filter responds to your playing.",
    ),
    (
        "mod.wave_synth.flt_decay",
        "How long the filter takes to finish its sweep.",
    ),
    (
        "mod.wave_synth.flt_depth",
        "How far the filter sweeps: higher values change the sound more drastically.",
    ),
    ("mod.wave_synth.syn_level", "Volume of the synth sound."),
    (
        "mod.octave.range",
        "The register the effect follows, all starting at B1 (open 7th string): RANGE1 up to \
         E6, RANGE2 up to E5, RANGE3 up to E4, RANGE4 up to E3.",
    ),
    ("mod.octave.level", "Volume of the note one octave down."),
    (
        "mod.heavy_octave.2oct_level",
        "Volume of the note two octaves down.",
    ),
    (
        "mod.pitch_shifter.voice",
        "1VOICE gives one shifted voice; 2VOICE adds a second. Either way the output is mono.",
    ),
    (
        "mod.pitch_shifter.mode1",
        "Response of the shifter: FAST, MEDIUM, SLOW respond slower in that order but wobble \
         less. MONO is for single notes.",
    ),
    (
        "mod.pitch_shifter.pitch1",
        "Pitch shift in semitones, up to two octaves up or down.",
    ),
    (
        "mod.pitch_shifter.fine1",
        "Fine tuning of the shift: 100 steps would equal one semitone.",
    ),
    (
        "mod.pitch_shifter.predelay1",
        "Delay before the shifted sound follows the direct sound. Normally 0.",
    ),
    ("mod.pitch_shifter.level1", "Volume of the shifted voice."),
    (
        "mod.pitch_shifter.mode2",
        "Second voice, used with 2VOICE: response of the shifter. FAST, MEDIUM, SLOW respond \
         slower in that order but wobble less. MONO is for single notes.",
    ),
    (
        "mod.pitch_shifter.pitch2",
        "Second voice, used with 2VOICE: pitch shift in semitones, up to two octaves up or down.",
    ),
    (
        "mod.pitch_shifter.fine2",
        "Second voice, used with 2VOICE: fine tuning; 100 steps would equal one semitone.",
    ),
    (
        "mod.pitch_shifter.predelay2",
        "Second voice, used with 2VOICE: delay before it follows the direct sound. Normally 0.",
    ),
    (
        "mod.pitch_shifter.level2",
        "Second voice, used with 2VOICE: its volume.",
    ),
    (
        "mod.pitch_shifter.feedback",
        "Amount of the shifted sound fed back into the shifter.",
    ),
    (
        "mod.harmonist.harmony1",
        "Interval of the harmony, up to two octaves up or down, following the scale of the \
         Master key. USER uses your own scale (the HR1 note settings).",
    ),
    (
        "mod.harmonist.harmony2",
        "Second voice, used with 2VOICE: interval of the harmony, following the scale of the \
         Master key. USER uses your own scale (the HR2 note settings).",
    ),
    ("mod.harmonist.level1", "Volume of the harmony voice."),
    (
        "mod.harmonist.level2",
        "Second voice, used with 2VOICE: its volume.",
    ),
    (
        "mod.harmonist.feedback",
        "Amount of the harmony sound fed back into the harmonist.",
    ),
    (
        "mod.harmonist.v1_harm_",
        "User scale of the first voice, used when HR1 harmony is USER: the shift in semitones \
         when you play this note. Names assume Master key C (Am); in another key the first \
         entry is the key's root.",
    ),
    (
        "mod.harmonist.v2_harm_",
        "User scale of the second voice, used when HR2 harmony is USER: the shift in semitones \
         when you play this note. Names assume Master key C (Am); in another key the first \
         entry is the key's root.",
    ),
    (
        "mod.ac_processor.ac_processor_type",
        "The acoustic guitar sound to model.",
    ),
    ("mod.ac_processor.bass", "Low-frequency tone."),
    ("mod.ac_processor.mid", "Midrange balance."),
    (
        "mod.ac_processor.mid_f",
        "Centre frequency of the Middle control.",
    ),
    ("mod.ac_processor.treble", "High-frequency tone."),
    (
        "mod.ac_processor.presence",
        "Balance of the very top end, above the treble.",
    ),
    (
        "mod.phaser.phaser_type",
        "Number of phaser stages: more stages give a deeper effect. BiPHASE uses two phase \
         shifters in series.",
    ),
    ("mod.phaser.rate", "Speed of the effect."),
    ("mod.phaser.depth", "Depth of the effect."),
    ("mod.phaser.manual", "Centre frequency of the effect."),
    (
        "mod.phaser.resonance",
        "Amount of feedback: higher values emphasise the effect for a more unusual sound.",
    ),
    (
        "mod.phaser.steprate",
        "Makes rate and depth change in steps; higher values give finer steps. OFF turns \
         stepping off.",
    ),
    ("mod.flanger.flanger_low_cut", LOW_CUT),
    (
        "mod.tremolo.waveshape",
        "Shape of the volume change: higher values make it steeper.",
    ),
    ("mod.tremolo.rate", "Speed of the volume change."),
    ("mod.tremolo.depth", "Depth of the volume change."),
    ("mod.rotary.rate_fast", "Speed of the rotation."),
    ("mod.rotary.depth", "Depth of the rotary effect."),
    ("mod.uni_v.rate", "Speed of the effect."),
    ("mod.uni_v.depth", "Depth of the effect."),
    (
        "mod.slicer.slicer_pattern",
        "The rhythm pattern used to chop the sound.",
    ),
    ("mod.slicer.rate", "Speed at which the sound is chopped."),
    (
        "mod.slicer.trigsens",
        "How hard you must pick to restart the pattern. Low values restart only on strong \
         notes; high values restart even on soft ones.",
    ),
    ("mod.vibrato.rate", "Speed of the vibrato."),
    ("mod.vibrato.depth", "Depth of the vibrato."),
    (
        "mod.ring_mod.ring_mod_mode",
        "NORMAL is a plain ring modulator. INTELLIGENT follows the pitch you play, so the \
         result keeps a sense of pitch; play single notes with it.",
    ),
    ("mod.ring_mod.freq", "Frequency of the internal oscillator."),
    (
        "mod.humanizer.humanizer_mode",
        "PICKING moves from vowel 1 to vowel 2 each time you pick; AUTO switches between them \
         automatically using Rate and Depth.",
    ),
    ("mod.humanizer.vowel1", "The first vowel."),
    ("mod.humanizer.vowel2", "The second vowel."),
    (
        "mod.humanizer.sens",
        "PICKING mode only: how hard you must pick for the effect. Low values need strong \
         picking; high values react to any picking.",
    ),
    (
        "mod.humanizer.rate",
        "How quickly it changes between the two vowels.",
    ),
    ("mod.humanizer.depth", "Depth of the effect."),
    (
        "mod.humanizer.manual",
        "AUTO mode only: time balance between the vowels. Below 50 vowel 1 is shorter; above 50 \
         it is longer.",
    ),
    (
        "mod.chorus.xoverf",
        "Frequency that divides the low band from the high band.",
    ),
    ("mod.chorus.low_rate", "Speed of the low-band chorus."),
    (
        "mod.chorus.low_depth",
        "Depth of the low-band chorus. Set 0 to use it as a doubling effect.",
    ),
    (
        "mod.chorus.low_predelay",
        "Delay of the low-band effect sound; longer values give a doubling effect.",
    ),
    (
        "mod.chorus.low_level",
        "Volume of the low-band effect sound.",
    ),
    ("mod.chorus.high_rate", "Speed of the high-band chorus."),
    (
        "mod.chorus.high_depth",
        "Depth of the high-band chorus. Set 0 to use it as a doubling effect.",
    ),
    (
        "mod.chorus.high_predelay",
        "Delay of the high-band effect sound; longer values give a doubling effect.",
    ),
    (
        "mod.chorus.high_level",
        "Volume of the high-band effect sound.",
    ),
    ("mod.ac_guitar_sim.top", "Volume of the high frequencies."),
    ("mod.ac_guitar_sim.body", "Amount of body resonance."),
    ("mod.ac_guitar_sim.low", "Volume of the low frequencies."),
    (
        "mod.phaser_90e.script",
        "Character of the phaser: off is the modern sound, on the vintage one.",
    ),
    ("mod.phaser_90e.speed", "Rate and depth of the phasing."),
    ("mod.flanger_117e.width", "Depth of the flanging."),
    ("mod.flanger_117e.speed", "Speed of the flanging."),
    (
        "mod.flanger_117e.regen",
        "Amount of feedback: higher values emphasise the effect for a more unusual sound.",
    ),
    ("mod.dc_30.selector", "Chorus or echo."),
    (
        "mod.dc_30.chorus_intensity",
        "CHORUS only: depth of the chorus.",
    ),
    (
        "mod.dc_30.echo_repeat_rate",
        "ECHO only: delay time, in milliseconds.",
    ),
    (
        "mod.dc_30.echo_intensity",
        "ECHO only: amount fed back; higher values give more repeats.",
    ),
    ("mod.dc_30.echo_volume", "ECHO only: volume of the echo."),
    ("mod.dc_30.input_volume", "Input level."),
    ("mod.dc_30.tone", "Tone of the effect."),
    (
        "mod.dc_30.output",
        "D+E mixes the direct and effect sound; D/E outputs them separately.",
    ),
    // unsure: the guide gives -24 to +24 without a unit; semitones as for the
    // pitch shifter.
    (
        "mod.pedal_bend.pitch_max",
        "Pitch shift, in semitones, with the expression pedal all the way down.",
    ),
    ("mod.pedal_bend.pedal_position", PEDAL_POS),
    // === delay, delay 2, solo delay ===
    ("delay.delay_type", "The kind of delay."),
    ("delay.time", "Delay time, in milliseconds."),
    (
        "delay.feedback",
        "Amount fed back into the delay: higher values give more repeats.",
    ),
    ("delay.high_cut", HIGH_CUT),
    ("delay.effect_level", "Volume of the delay sound."),
    ("delay.direct_mix", DIRECT_MIX),
    (
        "delay.taptime",
        "PAN type only: the right channel's delay time, as a percentage of the left channel's.",
    ),
    (
        "delay.mod_rate",
        "MODULATE and SDE-3000 types only: speed of the wavering in the delay sound.",
    ),
    (
        "delay.mod_depth",
        "MODULATE and SDE-3000 types only: depth of the wavering in the delay sound.",
    ),
    (
        "delay.vintage_lpf",
        "SDE-3000 only: models how the SDE-3000's frequency response depends on its delay range.",
    ),
    (
        "delay.vintage_filter",
        "SDE-3000 only: turns the filter on, for a natural-sounding echo.",
    ),
    (
        "delay.vintage_feedback_phase",
        "SDE-3000 only: phase of the repeats fed back. INVERSE inverts it.",
    ),
    (
        "delay.vintage_effect_phase",
        "SDE-3000 only: phase of the delay sound. INVERSE inverts it.",
    ),
    (
        "delay.vintage_mod_sw",
        "SDE-3000 only: turns the modulation on or off.",
    ),
    // === reverb ===
    ("reverb.reverb_type", "The kind of reverb."),
    ("reverb.reverb_time", "Length of the reverberation."),
    (
        "reverb.predelay",
        "Time before the reverb starts, in milliseconds.",
    ),
    ("reverb.reverb_low_cut", LOW_CUT),
    ("reverb.high_cut", HIGH_CUT),
    ("reverb.density", "Density of the reverb sound."),
    ("reverb.effect_level", "Volume of the reverb sound."),
    ("reverb.direct_mix", DIRECT_MIX),
    (
        "reverb.spring_color",
        "SPRING type only: the character of the spring reverb.",
    ),
    // === pedal FX ===
    (
        "pedal_fx.on",
        "Turns the pedal effect on or off. It is played with an expression pedal.",
    ),
    (
        "pedal_fx.pedal_fx_type",
        "The pedal effect: a wah, a pitch bend, or the Wah 95E.",
    ),
    // unsure: not in the manuals; follows the name.
    (
        "pedal_fx.foot_volume",
        "Foot volume level, normally moved by an expression pedal.",
    ),
    // === send/return, noise suppressor ===
    (
        "send_return.on",
        "Turns the effect loop on or off. It works only with a plug in the RETURN jack.",
    ),
    (
        "send_return.send_return_mode",
        "Whether the external effect unit is connected in series or in parallel.",
    ),
    (
        "send_return.send_level",
        "Level sent to the external effect unit.",
    ),
    (
        "send_return.return_level",
        "Level coming back from the external effect unit.",
    ),
    (
        "noise_suppressor.on",
        "Turns the noise suppressor on or off. It cuts hum and noise while following the \
         guitar's natural decay.",
    ),
    (
        "noise_suppressor.threshold",
        "Set it to suit the noise: higher for more noise. Too high can cut notes played with \
         the guitar volume down.",
    ),
    (
        "noise_suppressor.release",
        "Time from when the suppressor starts acting until the noise is silent.",
    ),
    (
        "master_key",
        "The key of the song. The Harmonist uses it to build harmonies in the right scale.",
    ),
    // === solo ===
    (
        "solo.on",
        "Turns the solo function on or off: a volume and tone change for solos.",
    ),
    ("solo.level", "Volume while solo is on."),
    (
        "solo_eq.on",
        "Turns the solo EQ on or off. It acts only while solo is on.",
    ),
    (
        "solo_eq.position",
        "Places the solo EQ before the amp (AMP IN) or after it (AMP OUT).",
    ),
    ("solo_eq.mid_freq", "Centre frequency of the mid band."),
    (
        "solo_eq.mid_q",
        "Width of the mid band: higher values affect a narrower range.",
    ),
    ("solo_eq.mid_gain", "Boost or cut of the mid band."),
    (
        "solo_delay.on",
        "Artist models only: turns the solo delay on or off. It acts only while solo is on.",
    ),
    (
        "solo_delay.carryover",
        "On lets the repeats ring on when you switch sounds or turn the delay off; off stops \
         them.",
    ),
    (
        "solo_delay.filter",
        "Gives the delay a natural analog delay or tape echo character, or OFF for none.",
    ),
    (
        "solo_delay.mod_sw",
        "Turns the modulation (wavering) of the delay sound on or off.",
    ),
    (
        "solo_delay.mod_rate",
        "Speed of the modulation in the delay sound.",
    ),
    (
        "solo_delay.mod_depth",
        "Depth of the modulation in the delay sound.",
    ),
    // === contour ===
    (
        "contour.on",
        "Turns the contour on or off. Contour changes the sound's tonal definition.",
    ),
    // unsure: assumed 0, 1, 2 = contour 1, 2, 3.
    (
        "contour.select",
        "Which of the three contour settings is used: 0 is contour 1, 1 contour 2, 2 contour 3.",
    ),
    // unsure: the manual says the three contours can be customised, nothing
    // about these parameters; the texts follow the names.
    (
        "contour_n.contour_type",
        "The basic contour curve this contour setting starts from.",
    ),
    (
        "contour_n.freq_shift",
        "Moves the frequency the contour acts on down or up.",
    ),
    // === controls (pedals and footswitches) ===
    (
        "controls.exp_pedal",
        "What an expression pedal on the amp's SEL CH1 CH2/EXP PEDAL jack controls.",
    ),
    (
        "controls.ga_fc_exp1",
        "What GA-FC expression pedal 1 controls.",
    ),
    (
        "controls.ga_fc_exp2",
        "What GA-FC expression pedal 2 controls.",
    ),
    (
        "controls.ga_fc_exp3",
        "What GA-FC expression pedal 3 controls.",
    ),
    (
        "controls.ga_fc_ex_exp1",
        "What GA-FC EX expression pedal 1 controls.",
    ),
    (
        "controls.ga_fc_ex_exp2",
        "What GA-FC EX expression pedal 2 controls.",
    ),
    (
        "controls.ga_fc_ex_exp3",
        "What GA-FC EX expression pedal 3 controls.",
    ),
    ("controls.ga_fc_fs1", "What GA-FC footswitch 1 does."),
    ("controls.ga_fc_fs2", "What GA-FC footswitch 2 does."),
    ("controls.ga_fc_fs3", "What GA-FC footswitch 3 does."),
    ("controls.ga_fc_ex_fs1", "What GA-FC EX footswitch 1 does."),
    ("controls.ga_fc_ex_fs2", "What GA-FC EX footswitch 2 does."),
    ("controls.ga_fc_ex_fs3", "What GA-FC EX footswitch 3 does."),
    (
        "controls.fs1_tip",
        "What the tip switch of a footswitch on the amp's SEL CH1 CH2/EXP PEDAL jack does.",
    ),
    (
        "controls.fs1_ring",
        "What the ring switch of a footswitch on the amp's SEL CH1 CH2/EXP PEDAL jack does.",
    ),
    // === variations (the three colours of each effect button) ===
    (
        "variations.booster_green",
        "The booster type stored for this colour of the BOOSTER button. Each press of the \
         button moves to the next colour.",
    ),
    (
        "variations.mod_green",
        "The MOD effect stored for this colour of the MOD button. Each press of the button \
         moves to the next colour.",
    ),
    (
        "variations.fx_green",
        "The FX effect stored for this colour of the FX button. Each press of the button moves \
         to the next colour.",
    ),
    (
        "variations.delay_green",
        "The delay type stored for this colour of the DELAY button. Each press of the button \
         moves to the next colour.",
    ),
    (
        "variations.reverb_green",
        "The reverb type stored for this colour of the REVERB button. Each press of the button \
         moves to the next colour.",
    ),
    (
        "variations.delay2_green",
        "The Delay 2 type for this colour. Delay 2 has no button of its own: it follows the \
         REVERB button's colour.",
    ),
    // unsure: not in the manuals; follows the value names.
    (
        "variations.reverb_layer_green",
        "What the REVERB slot plays in this colour: Delay 2 only, Delay 2 and reverb, or \
         reverb only.",
    ),
    (
        "variations.boost_selected",
        "Which colour of the BOOSTER button is lit, and so which stored booster type is in use.",
    ),
    (
        "variations.mod_selected",
        "Which colour of the MOD button is lit, and so which stored MOD effect is in use.",
    ),
    (
        "variations.fx_selected",
        "Which colour of the FX button is lit, and so which stored FX effect is in use.",
    ),
    (
        "variations.delay_selected",
        "Which colour of the DELAY button is lit, and so which stored delay type is in use.",
    ),
    (
        "variations.reverb_selected",
        "Which colour of the REVERB button is lit, and so which stored reverb and Delay 2 \
         types are in use.",
    ),
    // === assigns ===
    // unsure: the guide only says knobs and pedals can be assigned; the
    // numbers are the effect's parameters, which BOSS TONE STUDIO names.
    (
        "assign.knob",
        "Which of this effect's parameters the effect's knob on the amp panel adjusts.",
    ),
    (
        "assign.pedal",
        "Which of this effect's parameters the pedal moves when the pedal's function is set \
         to this effect's slot (BOOSTER, MOD, FX, DELAY, DELAY2 or REVERB).",
    ),
    (
        "assign.range.min",
        "Value of the assigned parameter with the pedal heel down.",
    ),
    (
        "assign.range.max",
        "Value of the assigned parameter with the pedal toe down.",
    ),
];

/// Catalogs that share another catalog's value texts.
const CATALOG_ALIASES: &[(&str, &str)] = &[
    ("booster_variation", "booster_type"),
    ("fx_variation", "fx_type"),
];

const PEDAL_WAH: &str = "Wah controlled in real time with an expression pedal.";
const PEDAL_BEND: &str = "Pitch bend played in real time with an expression pedal.";
const WAH_95E: &str = "Models the Dunlop EVH-95 wah, played with an expression pedal.";

/// Value help: (catalog, value, text).
const VALUES: &[(&str, u8, &str)] = &[
    // Booster types.
    (
        "booster_type",
        0,
        "Booster with a distinctive midrange. Before the preamp it suits solos.",
    ),
    (
        "booster_type",
        1,
        "Clean booster that also has a punchy clean tone of its own.",
    ),
    ("booster_type", 2, "Booster with a bright character."),
    (
        "booster_type",
        3,
        "Lustrous crunch with an amp-like distortion.",
    ),
    (
        "booster_type",
        4,
        "Overdrive with natural-feeling distortion.",
    ),
    ("booster_type", 5, "Warm overdrive."),
    ("booster_type", 6, "Distortion with thick distortion."),
    ("booster_type", 8, "Distortion suited to heavy riffs."),
    ("booster_type", 9, "Fuzz with rich harmonics."),
    (
        "booster_type",
        10,
        "Crunch of the BOSS BD-2 Blues Driver; follows your picking closely.",
    ),
    (
        "booster_type",
        11,
        "Models the BOSS OD-1: sweet, mild distortion.",
    ),
    (
        "booster_type",
        12,
        "Models the Ibanez TS-808 Tube Screamer.",
    ),
    ("booster_type", 13, "High-gain overdrive of the BOSS OD-2."),
    ("booster_type", 14, "Basic, traditional distortion."),
    ("booster_type", 15, "Models the ProCo RAT."),
    ("booster_type", 16, "Models the Marshall Guv'nor."),
    ("booster_type", 17, "Models the MXR Distortion+."),
    (
        "booster_type",
        18,
        "Models the BOSS MT-2 Metal Zone: metal sounds from old style to modern.",
    ),
    ("booster_type", 19, "Models the Fuzz Face: a fat fuzz."),
    ("booster_type", 20, "Models the Electro-Harmonix Big Muff."),
    (
        "booster_type",
        21,
        "Models the BOSS HM-2: cranked distortion with compression.",
    ),
    (
        "booster_type",
        22,
        "The BOSS ML-2 Metal Core, for fast metal riffs.",
    ),
    ("booster_type", 23, "Models the Klon Centaur."),
    // MOD/FX types.
    (
        "fx_type",
        0,
        "Touch wah: the wah filter follows how hard you play.",
    ),
    (
        "fx_type",
        1,
        "Wah that sweeps automatically in a repeating cycle.",
    ),
    ("fx_type", 2, PEDAL_WAH),
    (
        "fx_type",
        3,
        "Compressor: evens out the volume for long sustain, or tames peaks.",
    ),
    (
        "fx_type",
        4,
        "Limiter: holds down loud peaks to prevent distortion.",
    ),
    ("fx_type", 6, "Ten-band graphic equalizer."),
    ("fx_type", 7, "Four-band parametric equalizer."),
    (
        "fx_type",
        9,
        "Simulates other pickups and guitar bodies on one guitar.",
    ),
    ("fx_type", 10, "Volume swell, for a violin-like sound."),
    (
        "fx_type",
        12,
        "Synth sound driven by your guitar. Play single notes only.",
    ),
    (
        "fx_type",
        14,
        "Adds a note one octave down, for a fuller sound.",
    ),
    (
        "fx_type",
        15,
        "Shifts the pitch up or down, by up to two octaves.",
    ),
    (
        "fx_type",
        16,
        "Adds harmonies that follow the scale of the Master key. Play single notes only.",
    ),
    (
        "fx_type",
        18,
        "For acoustic-electric guitars: makes the pickup sound like a close microphone.",
    ),
    (
        "fx_type",
        19,
        "Whooshing, swirling sweep from phase-shifted sound mixed with the direct sound.",
    ),
    ("fx_type", 20, "Jet-plane-like, twisting sweep."),
    ("fx_type", 21, "Regular rise and fall in volume."),
    ("fx_type", 22, "Rotating speaker sound."),
    (
        "fx_type",
        23,
        "Models a Uni-Vibe: like a phaser, with its own throb.",
    ),
    (
        "fx_type",
        25,
        "Chops the sound in a rhythm pattern, like a backing phrase.",
    ),
    ("fx_type", 26, "Wavers the pitch slightly."),
    (
        "fx_type",
        27,
        "Ring modulator: bell-like, often unpitched tones.",
    ),
    ("fx_type", 28, "Human, vowel-like sounds."),
    (
        "fx_type",
        29,
        "Chorus with separate low and high bands, for a natural sound.",
    ),
    (
        "fx_type",
        31,
        "Makes an electric guitar sound like an acoustic.",
    ),
    ("fx_type", 35, "Models the MXR EVH-90 Phase Shifter."),
    ("fx_type", 36, "Models the MXR EVH-117 Flanger."),
    ("fx_type", 37, WAH_95E),
    (
        "fx_type",
        38,
        "Models the Roland DC-30, as a chorus or an echo.",
    ),
    (
        "fx_type",
        39,
        "Adds notes one and two octaves down; works with chords too.",
    ),
    ("fx_type", 40, PEDAL_BEND),
    // Pedal FX types.
    ("pedal_fx_type", 0, PEDAL_WAH),
    ("pedal_fx_type", 1, PEDAL_BEND),
    ("pedal_fx_type", 2, WAH_95E),
    // Delay types.
    ("delay_type", 0, "Simple mono delay."),
    (
        "delay_type",
        1,
        "Tap delay: divides the delay time and sends repeats to left and right.",
    ),
    ("delay_type", 2, "Stereo in and out delay."),
    ("delay_type", 6, "Plays the delayed sound backwards."),
    ("delay_type", 7, "Mild analog delay."),
    ("delay_type", 8, "Tape echo, with its typical wavering."),
    ("delay_type", 9, "Delay with a pleasant wavering."),
    (
        "delay_type",
        10,
        "Models the Roland SDE-3000 digital delay.",
    ),
    // Reverb types.
    ("reverb_type", 1, "A small room: warm reverberation."),
    (
        "reverb_type",
        3,
        "A concert hall: clear, spacious reverberation.",
    ),
    (
        "reverb_type",
        4,
        "Plate reverb: metallic, with distinct highs.",
    ),
    ("reverb_type", 5, "A guitar amp's built-in spring reverb."),
    ("reverb_type", 6, "Hall reverb with a pleasant wavering."),
    // Amp types: the panel knob, and the preamp types BOSS describes.
    (
        "amp_type",
        0,
        "Acoustic guitar amp, for plugging in an acoustic guitar.",
    ),
    (
        "amp_type",
        1,
        "Clean, natural sound. With the booster it also works for solos and lead.",
    ),
    (
        "amp_type",
        2,
        "Fat crunch that follows the nuances of your picking.",
    ),
    (
        "amp_type",
        3,
        "Covers crunch to high gain, depending on the gain setting.",
    ),
    (
        "amp_type",
        4,
        "Lead sound with an edge, from the BOSS WAZA brown sound.",
    ),
    // unsure: 1, 23 and 24 are taken to be the panel types of the same name
    // (8 and 11 were seen to follow the knob).
    (
        "preamp_type",
        1,
        "Acoustic guitar amp, for plugging in an acoustic guitar.",
    ),
    (
        "preamp_type",
        8,
        "Clean, natural sound. With the booster it also works for solos and lead.",
    ),
    (
        "preamp_type",
        11,
        "Fat crunch that follows the nuances of your picking.",
    ),
    (
        "preamp_type",
        23,
        "Lead sound with an edge, from the BOSS WAZA brown sound.",
    ),
    (
        "preamp_type",
        24,
        "Covers crunch to high gain, depending on the gain setting.",
    ),
    // unsure: the VARIATION button's alternative of each panel type.
    (
        "preamp_type",
        28,
        "The variation of the ACOUSTIC amp type (panel VARIATION button).",
    ),
    (
        "preamp_type",
        29,
        "The variation of the CLEAN amp type (panel VARIATION button).",
    ),
    (
        "preamp_type",
        30,
        "The variation of the CRUNCH amp type (panel VARIATION button).",
    ),
    (
        "preamp_type",
        31,
        "The variation of the LEAD amp type (panel VARIATION button).",
    ),
    (
        "preamp_type",
        32,
        "The variation of the BROWN amp type (panel VARIATION button).",
    ),
    (
        "cabinet_resonance",
        0,
        "Warm, sweet sound of a vintage cabinet.",
    ),
    (
        "cabinet_resonance",
        1,
        "Modern cabinet with a tight low end.",
    ),
    (
        "cabinet_resonance",
        2,
        "Powerful low end with a distinctive edge.",
    ),
    ("air_feel", 0, "Distant-mic sound, for recording."),
    ("air_feel", 1, "Close-mic sound, for playing live."),
    (
        "air_feel",
        2,
        "Blend of close and distant mics, for live or recording.",
    ),
    // EQ.
    ("eq_type", 0, "Four-band parametric equalizer."),
    (
        "eq_type",
        1,
        "Ten-band graphic equalizer, modelled on the BOSS GE-10.",
    ),
    ("eq_location", 0, "Before the effect chain."),
    ("eq_location", 1, "After the effect chain."),
    ("eq2_position", 0, "Before the amp in the effect chain."),
    ("eq2_position", 1, "After the amp in the effect chain."),
    // MOD/FX type settings.
    (
        "pedal_wah_type",
        0,
        "Models the Cry Baby wah popular in the 1970s.",
    ),
    ("pedal_wah_type", 1, "Models the VOX V846 wah."),
    ("pedal_wah_type", 2, "Wah with a bold tone."),
    (
        "pedal_wah_type",
        3,
        "Refined wah with no unusual character.",
    ),
    (
        "pedal_wah_type",
        4,
        "Wider-range wah for seven-string and baritone guitars.",
    ),
    (
        "pedal_wah_type",
        5,
        "Original wah that emphasises resonance like an analog synth filter.",
    ),
    ("comp_type", 0, "Models the BOSS CS-3."),
    (
        "comp_type",
        1,
        "Compressor with a stronger effect in the high end.",
    ),
    ("comp_type", 2, "Compressor with a light effect."),
    ("comp_type", 3, "Models the MXR Dyna Comp."),
    (
        "comp_type",
        4,
        "Modelled on the Dan Armstrong Orange Squeezer.",
    ),
    (
        "comp_type",
        5,
        "Applied heavily, gives a fat tone with boosted mids.",
    ),
    (
        "comp_type",
        6,
        "Applied heavily, gives a sweet tone with the highs cut.",
    ),
    ("limiter_type", 0, "Stereo limiter."),
    ("limiter_type", 1, "Models the dbx 160X."),
    ("limiter_type", 2, "Models the UREI 1178."),
    ("phaser_type", 0, "Four stages: a light phaser."),
    ("phaser_type", 1, "Eight stages: the popular phaser sound."),
    ("phaser_type", 2, "Twelve stages: a deep phaser."),
    ("phaser_type", 3, "Two phase-shift circuits in series."),
    ("guitar_sim_type", 0, "Single coil to humbucker."),
    ("guitar_sim_type", 1, "Humbucker to single coil."),
    (
        "guitar_sim_type",
        2,
        "Humbucker to a single-coil half tone.",
    ),
    (
        "guitar_sim_type",
        3,
        "Single coil to a hollow body, with body resonance.",
    ),
    (
        "guitar_sim_type",
        4,
        "Humbucker to a hollow body, with body resonance.",
    ),
    ("guitar_sim_type", 5, "Single coil to an acoustic guitar."),
    ("guitar_sim_type", 6, "Humbucker to an acoustic guitar."),
    ("guitar_sim_type", 7, "Piezo pickup to an acoustic guitar."),
    ("ac_processor_type", 0, "Small-bodied acoustic guitar."),
    (
        "ac_processor_type",
        1,
        "Standard, unadorned acoustic guitar.",
    ),
    ("ac_processor_type", 2, "Bright acoustic guitar."),
    ("ac_processor_type", 3, "Powerful acoustic guitar."),
    (
        "t_wah_mode",
        0,
        "Low pass filter: wah over a wide frequency range.",
    ),
    (
        "t_wah_mode",
        1,
        "Band pass filter: wah over a narrow frequency range.",
    ),
    ("polarity", 0, "The filter frequency falls as you play."),
    ("polarity", 1, "The filter frequency rises as you play."),
    ("ring_mod_mode", 0, "Plain ring modulator."),
    (
        "ring_mod_mode",
        1,
        "Follows the pitch you play, keeping a sense of pitch. Single notes only.",
    ),
    (
        "humanizer_mode",
        0,
        "Moves from vowel 1 to vowel 2 each time you pick.",
    ),
    (
        "humanizer_mode",
        1,
        "Switches between the two vowels automatically.",
    ),
    ("wave", 0, "Sawtooth wave."),
    ("wave", 1, "Square wave."),
    ("range", 0, "B1 to E6 (high E string, 24th fret)."),
    ("range", 1, "B1 to E5 (high E string, 12th fret)."),
    ("range", 2, "B1 to E4 (open high E string)."),
    ("range", 3, "B1 to E3 (D string, 2nd fret)."),
    ("voice", 0, "One shifted voice, mono output."),
    ("voice", 1, "Two shifted voices, mono output."),
    ("mode1", 0, "Fastest response, most wobble."),
    ("mode1", 1, "Medium response and wobble."),
    ("mode1", 2, "Slowest response, least wobble."),
    ("mode1", 3, "For single notes; chords may not work."),
    ("selector", 0, "Chorus effect."),
    ("selector", 1, "Echo effect."),
    ("output", 0, "Direct and effect sound mixed."),
    ("output", 1, "Direct and effect sound output separately."),
    ("filter", 0, "No filter."),
    ("filter", 1, "Natural analog delay character."),
    ("filter", 2, "Natural tape echo character."),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;
    use crate::codec::AreaMap;
    use crate::mk2;
    use std::collections::HashSet;

    const AREAS: &[(&str, AreaMap)] = &[
        ("setup", mk2::SETUP),
        ("system", mk2::SYSTEM),
        ("patch", mk2::PATCH),
    ];

    fn binds() -> impl Iterator<Item = (&'static str, &'static str)> {
        AREAS
            .iter()
            .flat_map(|(a, m)| m.binds.iter().map(move |b| (*a, b.path)))
    }

    /// Every key, alias and prefix names a real binding, so a typo fails.
    #[test]
    fn keys_name_real_bindings() {
        let base: HashSet<String> = binds().filter_map(|(a, p)| base_key(a, p)).collect();
        let mut seen = HashSet::new();
        for (k, text) in PARAMS {
            assert!(seen.insert(*k), "duplicate key {k}");
            assert!(base.contains(*k), "no binding for help key {k}");
            assert!(!text.is_empty() && text.ends_with('.'), "{k}: {text}");
        }
        for (from, to) in ALIASES {
            assert!(base.contains(*from), "no binding for alias {from}");
            assert!(
                lookup(PARAMS, to).is_some(),
                "alias {from} -> {to} has no text"
            );
        }
        for (from, _) in PREFIXES {
            assert!(
                binds().any(|(_, p)| p.starts_with(from)) || base.iter().any(|k| k.contains(from)),
                "prefix {from} matches nothing"
            );
        }
    }

    #[test]
    fn value_keys_name_real_values() {
        let mut seen = HashSet::new();
        for (cat, v, text) in VALUES {
            assert!(seen.insert((*cat, *v)), "duplicate {cat} {v}");
            let c = catalog(cat).unwrap_or_else(|| panic!("no catalog {cat}"));
            assert!(
                c.entries.iter().any(|(e, _)| *e == i64::from(*v)),
                "{cat} has no value {v}"
            );
            assert!(text.ends_with('.'), "{cat} {v}: {text}");
        }
        for (from, to) in CATALOG_ALIASES {
            let (f, t) = (catalog(from).unwrap(), catalog(to).unwrap());
            // Same values in the same order: the variation lists are the type
            // lists with shorter names.
            let vals =
                |c: &crate::codec::Catalog| c.entries.iter().map(|e| e.0).collect::<Vec<_>>();
            assert_eq!(vals(f), vals(t), "{from} vs {to}");
        }
        assert_eq!(value_help("fx_variation", 29), value_help("fx_type", 29));
        assert!(value_help("fx_type", 5).is_none());
    }

    #[test]
    fn shared_tables_resolve() {
        assert_eq!(
            param_help("patch", "fx.chorus.low_rate"),
            param_help("patch", "mod.chorus.low_rate")
        );
        assert_eq!(
            param_help("patch", "delay2.time"),
            param_help("patch", "delay.time")
        );
        assert_eq!(
            param_help("system", "tone_shape_2.peq_lowmid_q"),
            param_help("patch", "eq2.lowmid_q")
        );
        assert_eq!(
            param_help("patch", "assign.ga_fc_ex_exp3_range.delay_max"),
            param_help("patch", "assign.exp_pedal_range.booster_max")
        );
        assert!(param_help("patch", "mod.harmonist.v2_harm_11").is_some());
        assert!(param_help("patch", "panel.amp_type").is_none());
        assert!(param_help("nope", "booster.drive").is_none());
    }

    /// Reports the editable parameters still without help.
    #[test]
    fn coverage() {
        let mut total = 0;
        let mut missing = Vec::new();
        for (area, path) in binds() {
            if base_key(area, path).is_none() {
                continue;
            }
            total += 1;
            if param_help(area, path).is_none() {
                missing.push(format!("{area}.{path}"));
            }
        }
        println!(
            "help coverage: {} of {total} parameters; {} without help:",
            total - missing.len(),
            missing.len()
        );
        for m in &missing {
            println!("  {m}");
        }
        // Every MOD/FX type parameter, delay and reverb has help.
        assert!(
            !missing.iter().any(
                |m| ["patch.mod.", "patch.fx.", "patch.delay", "patch.reverb"]
                    .iter()
                    .any(|p| m.starts_with(p))
            ),
            "{missing:?}"
        );
    }
}

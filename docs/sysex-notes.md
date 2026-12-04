# KATANA SysEx notes

Running discovery log. BOSS publishes no MIDI implementation for the KATANA;
the parameter map is BOSS TONE STUDIO for KATANA MkII's own (BTS,
`address_map.js`), turned into `katana-core/src/mk2/` by `tools/gen/gen_map.py`.
Each fact says where it came from:

- **BTS**: BOSS TONE STUDIO for KATANA MkII 2.1.0 (build 47, address map dated
  2022-06-27), read from its embedded web UI (`reference/extract_bts_ui.py`).
  Roland's code: read locally, never committed.
- **community**: named source, cross-check only.
- **verified**: checked on a real KATANA-100 MkII with
  `tools/explore/katanaprobe.py` and the `katana` CLI.

Session 1 (below) verified reads, decoding and temporary-patch writes on a
KATANA-100 MkII.

## Session 0, 2026-11-27: BTS, offline

### Framing (BTS)

`product_setting.js`, `midi_controller.js`, `constant.js`:

| Field | Value |
|---|---|
| Header | `F0 41 <dev> 00 00 00 33 <cmd>`: model ID `00 00 00 33` (4 bytes) |
| Device ID | BTS's default is `10`, but it adopts byte 2 of the identity reply; the amp says `00` (session 1). Inbound DT1s with device ID `7F` are accepted too. |
| RQ1 / DT1 | `11` / `12`, 4-byte 7-bit address, 4-byte 7-bit size |
| Checksum | Roland: `(128 - sum(address + data) % 128) & 0x7F` |
| Chunking | `SYSEX_MAXLEN = 128`: reads and writes are split at 128 bytes |
| Pacing | `interval: 20` ms between messages, RQ1 timeout 15 s |

Address arithmetic is the usual packed 28-bit value (`nibble()` /
`_7bitize()` in `converter.js`); every address in `address_map.js` is in wire
form.

### Identity and model detection (BTS)

`midi_connect_controller.js` sends `F0 7E 7F 06 01 F7` and accepts a reply
whose bytes 0–1 are `F0 7E` and bytes 3–7 are `06 02 41 33 03` (family code
`33 03`). It then calls `modelInfo.setModel(msg.slice(20, 22))`: the **byte at
index 10**, the first revision byte, is the model code. `model_info.js` knows:

| Code | Model | Channels/bank | GA-FC | Solo delay | Power control |
|---|---|---|---|---|---|
| `05` | KATANA-50 Mk II | 2 | no | no | no |
| `06` | KATANA-100 Mk II | 4 | yes | no | no |
| `07` | KATANA-100/212 Mk II | 4 | yes | no | no |
| `08` | KATANA-HEAD Mk II | 4 | yes | no | no |
| `09` | KATANA Artist Mk II | 4 | yes | yes | yes |
| `0A` | KATANA-50 Mk II EX | 4 | yes | no | no |
| `0B` | KATANA Artist Mk II HEAD | 4 | yes | yes | yes |

Any other code makes BTS refuse the amp ("wrong device"). `katana-core`'s
`profile.rs` does the same: unknown codes and other generations are refused.

### Connect handshake (BTS)

1. Identity request; check the reply; adopt its device ID; pick the model.
2. RQ1 `7F 00 00 00` size 1: editor communication level. BTS for MkII expects
   **8**; lower means "update the amp", higher "update BTS".
3. DT1 `7F 00 00 01` = `01`: editor communication mode on.
4. Read patch names (stored patch name blocks), then the temporary patch,
   system and status areas, then RQ1 `7F 01 02 02` (GA-FC type).
5. On exit, DT1 `7F 00 00 01` = `00`.

### Address map (BTS)

| Area | Address | Contents |
|---|---|---|
| system | `00 00 00 00` | USB levels/loopback, global EQ (switch, type, position, PEQ, GEQ), line out air feel, expand mode, power-amp-in cab EQ |
| | `00 00 00 2E` / `2F` | tone shape select, power control (half power adjust) |
| | `00 00 00 30` / `50` / `70` | tone shapes 1–3 (BTS: `toneshape-*`; same layout as the global EQ) |
| | `00 00 01 10` … `01 20` | line out custom (switch, select, mic 1/2 type, distance, position), GA-FC SW1–5 functions |
| | `00 02 00 00` | MIDI: RX channel, CC numbers per function, PC number per channel |
| setup | `00 01 00 00` | current channel (`PATCH NUM`, two 7-bit bytes, 0 PANEL, 1–4 A CH1–4, 5–8 B CH1–4). BTS's `CURRENT_PATCH_NUMBER`. |
| stored patches | `10 0n 00 00`, n = 0–8 | PANEL, A CH1–4, B CH1–4 (BTS `UserPatch(1)`…`(9)`) |
| temporary patch | `60 00 00 00` | the edit buffer |
| commands | `7F 00 00 00` … | comm level, comm mode, running mode, comm revision; `7F 00 01 00` patch select, `7F 00 01 04` patch write; `7F 01 00 03` temp clear; `7F 01 01 00`–`07` panel buttons (amp variation, booster…reverb colour, delay/delay2 tap); `7F 01 02 01` amp-in slave mode, `7F 01 02 02` GA-FC type |

A patch is 31 blocks from the patch base: name `+00 00` (16 chars),
`Patch_0` `+00 10` (booster, amp, EQ), EQ 2 `+00 60`, MOD `+01 00`, FX
`+03 00`, delay `+05 00`, delay 2 `+05 20`, `Patch_1` `+05 40` (reverb, pedal
FX, foot volume, send/return, NS, master key, solo, contour), `Patch_2`
`+06 20` (chain, positions, variation types per colour, pedal and switch
functions, cabinet resonance), status `+06 50` (panel knob positions and
LEDs), knob/pedal/GA-FC assigns `+07 00` … `+0E 30`, control assigns `+0F 00`,
FS1 tip/ring `+0F 08`, solo EQ and solo delay `+0F 10`, contours 1–3 `+0F 30`
… `+0F 40`.

**Open question 5 (effect parameter layout) is answered by the map:** MOD and
FX each hold **every** effect type's parameters in fixed sub-ranges of one
225-byte block (T.Wah at `+01`, … Chorus at `+B7`, … Pedal Bend at `+DD`);
the TYPE byte only selects which one runs. The document keeps them all
(`mod.chorus.*`, `mod.phaser.*` …), and the editor shows the group for the
current type (`FX_TYPE_GROUPS`).

Each knob (booster, MOD, FX, delay, reverb) also stores a type per colour
(`Patch_2`: `FXBOX_ASGN_*_G/R/Y`) and which colour is selected
(`FXBOX_SEL_*`).

**The effect's type is a copy of the lit colour's type** (checked in all ten
session 1 dumps): `booster.booster_type` = `variations.booster_<lit>`, the
same for MOD, FX, delay and reverb, and `delay2.delay_type` =
`variations.delay2_<lit reverb colour>`; Delay 2 has no button and follows
the reverb colour. BTS's detail pages edit only the lit type; its EFFECTS
page assigns the three colours. To light another colour BTS writes the panel
button command `7F 01 01 01`–`05` and lets the amp swap the types; it never
writes `FXBOX_SEL_*` itself. The web editor keeps the copy and the colour
equal when you change either (writes both); see Q8.

### Reads and writes (BTS)

- Every block is read with RQ1s of at most 128 bytes; padding bytes inside a
  block are read and written too.
- BTS writes a patch's blocks in a fixed order (`editor_setting.js`), not
  address order; `katana-core` follows it (`PATCH_WRITE_ORDER`).
- When BTS loads a library patch into the temporary patch it **leaves out the
  status block** (`librarian_setting.js` `ExclusionSet`); writes to stored
  patches include it. The `edit` area does the same. Whether writing status
  to the temporary patch moves the amp's knob state is unknown.
- Saving to a channel: the librarian writes the patch blocks straight to
  `10 0n 00 00`; `writeCommand` is a no-op. The patch-write command
  `7F 00 01 04` is used only by the "write" dialog (temporary → channel).

### Value names (BTS)

From BTS's selectors and display strings (`export/layout.div`,
`export/item.json`, extracted by `tools/gen/btsnames.py`): booster, MOD/FX,
delay, reverb and pedal FX types, wah/comp/limiter/sim types, EQ frequency
tables, chain patterns, pedal and footswitch functions, MIDI channels and CC
numbers, line-out mic settings, tone shape positions, contour types. The
panel's AMP TYPE knob (`Status` byte 0) is ACOUSTIC, CLEAN, CRUNCH, LEAD,
BROWN; the internal preamp type (`PRM_PREAMP_A_TYPE`, 0–32) has no names in
BTS.

Gaps in BTS's lists, values the amp might still hold: booster types 7, 24,
25; MOD/FX types 5, 8, 11, 13, 17, 24, 30, 32–34; delay types 3–5; reverb
types 0 and 2. These are probably MkI-era types BTS hides.

## Session 1, 2026-11-27: KATANA-100 MkII over USB

Probe: `katanaprobe.py read`, `devtest`, `revtest`; logs in
`tools/explore/logs/` (gitignored). Dumps in `katana-core/tests/fixtures/`.

- **Identity (verified, Q1):** `F0 7E 00 06 02 41 33 03 00 00 06 00 00 00 F7`.
  Family `33 03`, family number `00 00`, revision `06 00 00 00`: byte 10 is
  `06`, KATANA-100 Mk II, as BTS says.
- **Device ID is `00`, not `10` (verified).** The identity reply carries `00`
  in byte 2; RQ1s sent with device ID `10` get **no answer**, `00` and `7F`
  do. `DEVICE_ID_DEFAULT` is now `00`; the CLI's `--device` (default 0) is
  the wire ID.
- **Comm level (verified):** `7F 00 00 00` reads `08`. Editor mode on/off
  (`7F 00 00 01`) accepted.
- **Reads work outside editor mode** (verified): the current channel
  (`00 01 00 00`) answered before editor mode was switched on.
- **Q2 (verified):** an RQ1 of up to 128 bytes, or a whole 225-byte block,
  comes back as one DT1. An RQ1 across the whole patch span
  (`60 00 00 00`, `0F 48`) comes back as 241-byte DT1s covering the span,
  padding included, except that `60 00 07 44`–`07 7F` is skipped. Reads
  across system blocks (`00 00 00 00`, 64 bytes) come back as one frame.
- **Map and codec (verified):** system, setup, temporary patch and all nine
  stored patches decode, pass the typed model and re-encode to the amp's
  bytes exactly (`tests/fixtures_round_trip.rs`). Factory names: PANEL and A2
  `KATANA Mk2`, A1/A3/A4 `Classic Crunch`, B1 `Echo Crunch`, B2 `Modern
  Lead`, B3 `Vintage Clean`, B4 `Modern Power`. A1's preamp type 8 is CLEAN
  and its panel AMP TYPE is CLEAN, consistent with the community names.
- **Temporary-patch writes (verified):** a one-byte DT1 to
  `60 00 05 48` (reverb effect level) reads back, and restores. `katana sync
  edit` of a whole patch (status block left out) lands: dump, diff clean.
- **Panel status is derived and lags:** after a sync that changed the reverb
  level, a dump straight away showed `panel.reverb` (knob position) one step
  off; a later dump showed it back in step. The amp recomputes the status
  block itself after parameter writes.
- **Speed:** with 300 ms of quiet per RQ1, a patch (33 RQ1s) takes ~10 s;
  replies come back within a few ms, so the editor's completion-by-byte-count
  is what keeps it fast.

- **Q3, panel feedback (verified, editor mode on):** every knob step pushes
  two one-byte DT1s about 20 ms apart: the patch parameter and its status
  byte (e.g. TREBLE: `60 00 00 26` `amp.treble`, then `60 00 06 55`
  `panel.treble`). The two can differ by a few steps mid-turn and agree once
  the knob stops. An effect knob (DELAY) pushes its effect level, feedback,
  on/off, `panel.delay` and the LED colour. The reverb colour button pushed
  `variations.reverb_selected`, `reverb.reverb_type`, `delay2.delay_type`,
  `panel.reverb` and the LED. AMP TYPE pushes `panel.amp_type` (2 CRUNCH)
  and `amp.preamp_type` (11 CRUNCH). Without editor mode, a 3-minute listen
  heard nothing (nobody touched the amp then, so this is not conclusive).
- **Q4, channel change (verified, panel buttons):** no Program Change. The
  amp pushes `00 01 00 00` = `00 0n` (the new channel), then the whole new
  temporary patch as 241-byte DT1s (`60 00 00 00` … `60 00 0F 44`+4, the
  same `07 44`–`07 7F` hole as Q2). Selecting PANEL also pushes the panel
  knob positions one by one afterwards. `device::collect` reassembles blocks
  from frames that merely cover them, so the push decodes
  (`pushed_patch_dump_decodes`).

## Open questions for the hardware

1. *(answered, session 1)*
2. *(answered, session 1)*
3. *(answered, session 1)*
4. *(answered, session 1, panel buttons; GA-FC not tried)*
5. *(answered by BTS, above)*
6. Can BTS `.tsl` liveset files be imported? (format: JSON; BTS's
   `liveset_converter.js` and `ktn_mk1_model.js` read them.)
7. *(answered, session 2, below)* Stored writes persist across a power cycle.
8. *(answered for reverb, session 2, below)* How colours behave.

### Q7, persistence (verified, session 2, 2026-12-04)

A4 renamed to `Classic Crunch2` with `sync a4 --verify` in session 1 still
read `Classic Crunch2` after the amp was switched off and on. Restored from
the backup with `sync a4 --verify` (passed).

### Q8, colours (verified for reverb, session 2, `katanaprobe.py colourtest`)

Temporary patch, editor mode on, amp on A: CH1 with reverb red (SPRING,
delay 2 type 7) lit. Every step was put back; a dump before and after
matched.

- **Writing `variations.reverb_selected` switches like the button.** Writing
  2 (yellow) made the amp set `reverb.reverb_type` 3 and `delay2.delay_type`
  8 (the yellow slots), move `panel.reverb` and set the LED to yellow, and
  push those four bytes (`60 00 05 21`, `05 41`, `06 5B`, `06 61`). Writing
  1 back restored it all.
- **Writing only the type rewrites the lit colour's slot.** Writing
  `reverb.reverb_type` 4 made `variations.reverb_red` 4 as well (pushed
  `60 00 06 31`). So the amp keeps type = lit colour's slot both ways.
- **`7F 01 01 05` = one press of the REVERB colour button:** red → yellow →
  green → red, three presses back to the start. The effect stays on. Each
  press pushes `variations.reverb_selected` (`60 00 06 3D`), the reverb and
  delay 2 types, `panel.reverb` and the LED. Layer modes (all REVERB here)
  were not touched.
- The web editor writes both the colour and the type; the amp accepts that
  (the second write agrees with what the first one did). Writing just the
  colour would be enough.

### Q7, channel select (verified, session 1)

- Writing `00 01 00 00` = `00 0n` **switches channels, but only in editor
  mode.** Outside editor mode the write is ignored (the CLI's first `load a2`
  left the amp on PANEL). In editor mode the amp answers exactly as for a
  panel button: it pushes `00 01 00 00` and the whole new patch (Q4).
- Timing: editor on, select, editor off back to back (0 ms gaps) works while
  the port stays open. With 0 ms gaps **and the port closed straight after**,
  the write is lost; with 8 ms gaps it lands even when the port closes at
  once. The kit's `load` sends recall frames with no gap and exits, so
  `katana load` does not switch channels yet (kit fix pending). The web
  editor keeps its port open and paces at 20 ms, so it is not affected.
- `recall()` now sends editor on, select, editor off.

### Stored-patch write (verified, session 1, user approved)

- `katana sync a4` (DT1s straight to `10 04 00 00`, all blocks including
  status, outside editor mode) **lands**: a name change read back, the
  temporary patch untouched. Restoring the backup the same way worked too.
- **The amp rewrites `Patch_1` + `0x40`–`0x53` on every stored write.**
  BTS marks `+0x32`–`0x53` as padding; the 20 bytes there are a
  permutation of 0–19 (an internal processing order?). Every factory channel
  held `11 0B 0F 05 06 02 0D 0C 04 01 07 08 09 12 00 03 0A 13 0E 10`; after
  any stored write A4 holds `0B 0F 05 06 0A 02 04 00 0D 0C 01 07 11 08 09 12
  03 0E 10 13`, even when the original bytes are written back. Temporary-patch
  writes leave it alone. No audible effect checked.
- **So the codec treats those 20 bytes as the amp's** (`Block::owned`, from
  `AMP_OWNED` in `gen_map.py`): not in the document, never written (Patch_1
  goes out as two DT1s around them), filled with the factory table only in a
  liveset export. With that, `katana sync a4 --verify` passes on the amp.
- `katana load` works with midi-access-kit 0.6.1 (frames paced, 300 ms
  settle); a `dump` straight after it is answered.

### Community cross-check (2026-11-27)

Sources: VController_v3 (Catrinus Feddema, GPL-2.0-or-later,
`Firmware/VController_v3/MD_KTN.ino`); Katana MkII FxFloorBoard (Colin
Willcocks, GPL, `midi.xml` v2.02 in the 2024-05-15 source zip); rawo/katana-ts
(Apache-2.0) for Gen 3. Names and numbers only; no code used.

- **Amp type address agrees with BTS:** both put the MkII preamp type at
  `60 00 00 21` (`Patch_0` + `11`); `60 00 00 51` is the MkI address.
- **Preamp type names** (`preamp_type` catalog) come from FxFloorBoard,
  checked against VController: 0 NATURAL CLEAN … 24 LEAD, 28–32 the five
  panel types' variations. 25–27 are named nowhere for MkII.
- **Model byte agrees with BTS:** FxFloorBoard reads identity byte 10 too,
  rejects `< 5` as MkI, and maps 5–11 to the same seven MkII models.
  VController instead reads `7F 00 00 00` and treats `> 5` as MkII (BTS
  expects 8). `profile.rs` now refuses codes 0–4 as MkI by name.
- **Gen 3** answers with family `07 05` and uses model ID `01 05 07` and a
  different map (katana-ts captures). `profile.rs` refuses it by name.
- **Types BTS hides** have MkI names in both tools: MOD/FX 5 DIST, 8 TONE
  MOD, 11 DEFRET, 13 SITAR SIM, 17 SOUND HOLD, 24 PAN, 30 SUB DELAY,
  32 ROTARY 2, 33 TERA ECHO, 34 OVERTONE (VController has no MkII parameter
  block for any of them); delay 3–5 DUAL SERIES / PARALLEL / L/R; reverb 0
  AMBIENCE, 2 HALL 1; booster 7 LEAD DS (VController). Not added to the
  catalogs: whether a MkII accepts them is unknown.
- **Editor mode:** both tools switch `7F 00 00 01` on and off; FxFloorBoard
  treats short inbound DT1s (e.g. `60 00 06 xx`) as panel feedback. Still
  to verify (question 3).

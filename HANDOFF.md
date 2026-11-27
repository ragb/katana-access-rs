# katana-access-rs: handoff prompt

Start a session in `C:\Users\ruian\Documents\dev\katana-access-rs` and paste
everything below the line.

---

Build **`katana-access-rs`**: a SysEx codec, CLI, MCP server and WASM bindings
for the **BOSS KATANA** amplifier family, as another device "access" crate on
`midi-access-kit`. Then add a Katana editor to able-midi. Follow the existing
crates exactly; only the address map is new.

The target hardware is a **KATANA-100 MkII** (combo). Design for the whole
family from the start, but implement and verify only the MkII now:
- one generation-independent codec;
- a **model profile** that holds the address map and value catalogs for each generation (MkI, MkII, Gen 3) and variant (50 / 100 / Head / Artist / 212 / Air).

Unknown generations must be refused, not guessed.

## Where things are

| What | Where |
|---|---|
| This crate (new, empty except this file) | `C:\Users\ruian\Documents\dev\katana-access-rs` |
| Template to copy: layout, Cargo workspace, CLI, wasm, docs, CI | `..\ir200-access-rs` (github.com/ragb/ir200-access-rs). It is the newest crate, on Rust 2024 and kit v0.6.0, and it also has an MCP binary (`ir200\src\bin\mcp.rs`). |
| Second template (BOSS, patch areas, PC map, the clearest README) | `..\re202-access-rs`, `..\md-500-access-rs` |
| Closest in size (big patch with many modules, community-sourced map, patch-library import) | `..\gr55-access` (remote: github.com/ragb/gr55-access-rs) |
| Shared kit: `Device` trait, codec helpers, CLI engine, MCP server | `..\midi-access-kit` (github.com/ragb/midi-access-kit, pinned by tag `v0.6.0`) |
| The editor to integrate into | `..\midi-ccess` (local folder name; remote github.com/ragb/able-midi) |
| How the IR-200 was done end to end: read it first | `..\ir200-access-rs\HANDOFF.md`, `..\ir200-access-rs\docs\sysex-notes.md` |

Read those two IR-200 files and `..\midi-access-kit\README.md` before writing
code. Match the crate structure:
- `katana-core`: pure codec, no I/O, wasm-compatible.
- `katana`: CLI = `midi_access_cli::run::<Katana>()`, plus a `katana-mcp` bin like `ir200-mcp`.
- `katana-wasm`.
- `schemas\`.
- `docs\sysex-notes.md`: a running discovery log.
- `tools\explore\` for Python probes.
- Fixtures from real dumps under `katana-core\tests\fixtures\`.

## Sources of truth, in order

BOSS does not publish a SysEx implementation for the Katana. Build the map from:

1. **BOSS TONE STUDIO for KATANA MkII** (BTS). It's BOSS's own editor, and probably the same CEF/HTML-JS kind of app as IR Loader. If so, its UI is a plain zip inside the exe, holding an `address_map.js`-style file with every parameter (address, size, encoding, offset, min/max). Adapt `..\ir200-access-rs\reference\extract_ir_loader_ui.py`.
   - Extract into `reference\` (gitignored).
   - It's Roland's code: **read it, never commit it**.
   - Generate the Rust tables from it with a script, as `reference\mkparams.py` did for the IR-200. Don't hand-type them.
   - If BTS isn't installed, stop and ask me to install it. Don't download it yourself.
2. **Community work.** Use it to cross-check BTS and to name values; never copy code (check each license and credit what you use):
   - **FxFloorBoard for Katana**, Colin Willcocks' open-source editor. Like FloorBoard for the GR-55, it has full parameter tables.
   - **VController** (github.com/sixeight7/VController_v3). It's already credited on the About page and has Katana SysEx notes.
   - Forum threads (vguitarforums.com Katana section).
3. **The BOSS Owner's Manual and Parameter Guide for the MkII.** Use these for value names (amp types, effect types, footswitch functions). The address map has no names.

Record where each fact came from in `docs\sysex-notes.md`.

## Protocol: community knowledge, verify every line on the amp

| Field | Expected (verify) |
|---|---|
| Framing | standard Roland: `F0 41 <dev> <model> <cmd> <addr×4> <data|size×4> <sum> F7` |
| Model ID | `00 00 00 33` for MkI and MkII. Gen 3 may differ: check. |
| Device ID | `10` |
| RQ1 / DT1 | `11` / `12`, 4-byte 7-bit addresses; Roland checksum over address + data. Use `midi_access_core::codec::checksum`. |
| Editor mode | DT1 `7F 00 00 01` = `01` on connect, `00` on disconnect. Always switch it off, including on errors and Ctrl+C. Once it's on, the amp is expected to push DT1s for panel changes. |
| Identity | `F0 7E 7F 06 01 F7`; log the full reply. The revision bytes tell MkI / MkII / Gen 3 apart, so use them to pick the model profile. |
| Areas (to confirm from BTS) | current patch temp (edit buffer); stored patches (Panel + CH A1–A4, B1–B4 on MkII); system / global (incl. global EQ, power-amp, USB levels); commands under `7F …` |

The MkII patch is much bigger than the IR-200's: about five effect slots (Booster, Mod, FX, Delay ×2, Reverb), each with many types and per-type parameters, plus amp, EQ, NS, send/return, solo, pedal FX, and the GA-FC footswitch assignments. Expect several RQ1 replies per area. Check how oversized reads are split (see the RE-202 notes).

USB on Windows probably needs the BOSS KATANA MkII driver. Find out whether the port name is `KATANA` or something else. **Only one program can open the port:** BTS must be closed.

## Safety rules while exploring

- **The amp is loud.** Never write amp volume, master, power-amp or boost levels above their current value without asking me. When testing writes, use a harmless parameter, such as a reverb mix or a patch name character, at low volume.
- Reads (RQ1) are always fine. The only write needed for reading is the editor-mode switch, and it must be switched off again.
- Writing to the temporary patch (edit buffer) is fine once reads round-trip.
- Writes to stored patches (CH A1–B4), the system area, or anything under `7F` other than editor mode: only with `--verify` and after asking me. That includes patch write/store, factory reset, init and running mode.
- Do not go down the firmware route. This project is MIDI only.

## Open questions to settle on hardware first

Log each answer in `docs\sysex-notes.md`:

1. The identity reply bytes. Do they tell MkI, MkII and Gen 3 apart?
2. The exact addresses and sizes of temp, stored patches and system. Does RQ1 on a whole area return one DT1 or several?
3. **In editor mode, does the amp push a DT1 for every knob, button and channel change?** This decides the live screen-reader feedback, as on the IR-200: "Gain 72" on a knob turn, patch name on a channel change.
4. On a channel change (front panel or GA-FC), what arrives: a patch-select DT1, a full temp dump, a program change?
5. Do the per-type effect parameters live in fixed blocks per effect type, or one block reinterpreted by type? This decides the YAML shape and how the editor shows only the active type's controls.
6. Can BTS-exported `.tsl` liveset files be imported, the way GR-55 community patch libraries are? It would let people bring their tone libraries over. The format is JSON-ish.

## Then: able-midi

Add the Katana the same way the IR-200 was added:
- `scripts\fetch-wasm.mjs` `TARGETS`
- `src\lib\devices\registry.ts`
- a `src\routes\katana\` editor
- the CI artifact `katana-wasm-pkg`
- `workflow_dispatch` in CI

The able-midi deploy token (`WASM_ARTIFACT_TOKEN`) must also cover the new repo. Ask me to add it; never handle tokens.

The editor has to follow the house rules:
- Native HTML controls and textbook ARIA first.
- Every control announces name, value and unit. Test with NVDA.
- `p`/`n` for prev/next, `Ctrl+S` save, `Ctrl+Shift+S` save as, and Save | Save as… buttons in the header.

Present the effect chain one slot at a time, showing only the active type's parameters.

Mark the editor **beta** until it has round-tripped on the amp.

Add a sentence on how the Katana editor was made to the device-quirks paragraph of the About page. Keep it plain language, with no build-tech mentions, and don't make it its own section.

## First steps

1. Scaffold the workspace from ir200-access-rs: same kit tag, edition 2024, same CI with `workflow_dispatch`, a clippy step, and wasm-pack via `taiki-e/install-action`.
2. Extract BTS and generate the MkII parameter tables. Put model and generation differences behind a `ModelProfile`.
3. `tools\explore\`: a Python probe that does identity, editor mode on, area reads, logging of every inbound message, and editor mode off. Capture fixtures for each area.
4. Implement `Device for Katana` with areas `edit` (temp), `system` and per-slot stored patches, as in the RE-202 and IR-200. Round-trip tests against the fixtures, then CLI `dump` / `show` / `diff` on the amp.
5. `katana-mcp`, with `--read-only` and a test that no write can address `7F` other than editor mode, as `writes_never_address_the_command_area` does in ir200-core.
6. able-midi integration, push, check CI is green, redeploy.

Commit and push straight to `main` in each repo; no PRs.

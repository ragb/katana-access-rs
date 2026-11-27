# katana-access-rs

SysEx codec, CLI, MCP server and WASM bindings for the **BOSS KATANA**
amplifier family. It is one of the device "access" crates behind the
[able-midi](https://github.com/ragb/able-midi) accessible editor, built on
[`midi-access-kit`](https://github.com/ragb/midi-access-kit).

BOSS publishes no MIDI implementation for the KATANA. The parameter map, the
value names and the display formats come from BOSS TONE STUDIO for KATANA MkII
(BTS) itself, and are generated into Rust rather than typed by hand. The
framing is shared by the family; the address map belongs to a generation.
**Only the MkII is implemented**, and the identity reply decides: any other
generation, or a model code this crate does not know, is refused. See
[`docs/sysex-notes.md`](docs/sysex-notes.md) for every fact and its source.

Status: built from BTS, **not yet verified on an amp**.

## Crates

| Crate | What it is |
|-------|-----------|
| **`katana-core`** | Pure codec: `Device` impl, model profiles, table-driven parameter codec, SysEx framing, live change descriptions, `.tsl` liveset import/export. No I/O; compiles for `wasm32-unknown-unknown`. |
| **`katana`** | CLI (`katana`) and MCP server (`katana-mcp`): the generic `midi-access-cli` / `midi-access-mcp` engines dispatched through `Device for Katana`. |
| **`katana-wasm`** | `wasm-bindgen` + TypeScript bindings for the editor. |

## Areas

| Area | Address | Contents |
|------|---------|----------|
| `setup` | `00 01 00 00` | current channel: 0 PANEL, 1–4 A CH1–4, 5–8 B CH1–4 |
| `system` | `00 00 00 00` … `00 02 00 00` (11 blocks) | USB, global EQ, tone shapes 1–3, line out (air feel, custom mics), power-amp-in cab EQ, power control, GA-FC switches, MIDI |
| `edit` | `60 00 00 00` (31 blocks) | the temporary patch: name, booster, amp, EQ 1/2, MOD, FX, delay 1/2, reverb, pedal FX, send/return, noise suppressor, solo, contour, chain, colour variations, panel status, assigns, solo EQ/delay |
| `panel`, `a1` … `b4` | `10 0n 00 00` | the stored patches (same document as `edit`); `panel` is read-only |

MOD and FX keep every effect type's parameters (`mod.chorus.*`,
`mod.phaser.*` …); `fx_type` picks the one that runs. Writing `edit` leaves out
the panel status block, as BTS does when it loads a patch.

## CLI

```
katana dump <area> -o <file>             # read an area off the amp into YAML
katana sync <area> -i <file> [--verify]  # write it back (edit = the temporary patch)
katana sync edit -i <file> --store A1    # also save it to channel A1 (A1-B4)
katana load B2                           # select a channel (PANEL, A1-B4)
katana show | lint | diff | schema | catalog | resolve   # offline
katana identity | ports
```

Value names work anywhere a number does (`booster_type: BLUES DRIVE`,
`fx_type: CHORUS`, `chain_pattern: CHAIN3-1`); `katana resolve` shows the
numbers they become. `katana catalog` lists every parameter and value list.

## MCP server

`katana-mcp` serves the parameter metadata, catalogs, schemas and initial
patches to an assistant over the Model Context Protocol, plus `dump` / `sync`
when given a port:

```sh
cargo install --path katana --bin katana-mcp
claude mcp add katana -- katana-mcp --port KATANA
```

```json
{ "mcpServers": { "katana": { "command": "katana-mcp", "args": ["--port", "KATANA"] } } }
```

`sync edit` writes the temporary patch only; saving to a channel needs the
explicit `store` argument. `--read-only` serves everything but refuses writes.
Nothing the server or CLI sends addresses the `7F` command area (running mode,
patch write, temp clear, panel buttons).

## Wire protocol

Roland SysEx, 4-byte model ID `00 00 00 33`, device ID `10`, RQ1 `11` / DT1
`12`, Roland checksum over address and data. Addresses and sizes are four
7-bit bytes; reads and writes are split at 128 bytes. The identity reply's
family code is `33 03` and its first revision byte is the model (`06` =
KATANA-100 Mk II). Editor communication mode (`7F 00 00 01` = 1) is expected
to make the amp push DT1s for panel changes; `katana_core::describe` turns
those into labelled, spoken values.

## BOSS TONE STUDIO livesets

`katana_core::tsl` reads and writes BTS `.tsl` livesets (JSON whose patches
hold each block's bytes), so tone libraries move both ways.

## How the tables are generated

```sh
py reference/extract_bts_ui.py "C:\Program Files (x86)\BOSS\BOSS TONE STUDIO for KATANA MkII\BOSS TONE STUDIO for KATANA MkII.exe" reference/bts-ui
py tools/gen/btsnames.py reference/bts-ui/html > reference/names.json
py tools/gen/gen_map.py reference/bts-ui/html/js/config/address_map.js reference/names.json katana-core/src/mk2
tools/regen-schemas.sh
```

BTS's files are Roland's and are never committed; the generated
`katana-core/src/mk2/{map,doc}.rs` and `tools/explore/katana_map.json` are.
The only hand-written part is the document shape (`SPEC` in `gen_map.py`):
which parameter lands at which path. Bytes no parameter names, padding
included, are kept per block under `reserved` so a dump re-encodes byte-exact.

## Development

```sh
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets --all-features
cd katana-wasm && wasm-pack build --target web --release
tools/regen-schemas.sh
```

Hardware probes live in `tools/explore/` (Python, `mido`): they read, switch
editor mode on and off again, and make one reversible reverb-level write on
request. Close BOSS TONE STUDIO first: only one program can open the amp's
port.

## License

MIT.

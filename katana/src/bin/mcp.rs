//! `katana-mcp` — the KATANA's MCP server.
//!
//! Exposes the KATANA MkII's parameter metadata, value catalogs, JSON Schemas
//! and initial patches to an assistant over the Model Context Protocol, and —
//! given a port — lets it read the amp's areas, edit them, and write them back.
//!
//! ```json
//! { "mcpServers": {
//!     "katana": { "command": "katana-mcp", "args": ["--port", "KATANA"] }
//! }}
//! ```
//!
//! Without `--port` only the offline authoring tools are available. `sync` of
//! the `edit` area writes the amp's temporary patch (`60 00 00 00`), which is
//! what it plays and what a channel change discards; saving to a channel
//! (A1–B4) is a separate, explicit `store` argument on that tool, and copies
//! the document into that channel's own address range. The PANEL memory is
//! never written. Nothing the server sends addresses the `7F` command area
//! (running mode, patch write, temp clear, panel buttons). `--read-only`
//! refuses writes altogether.

use clap::Parser;
use midi_access_mcp::MidiConfig;

#[derive(Parser)]
#[command(
    name = "katana-mcp",
    version,
    about = "MCP server for the BOSS KATANA MkII."
)]
struct Cli {
    /// MIDI port name substring for both directions (e.g. "KATANA").
    #[arg(long)]
    port: Option<String>,
    /// MIDI input port substring (overrides --port).
    #[arg(long)]
    input_port: Option<String>,
    /// MIDI output port substring (overrides --port).
    #[arg(long)]
    output_port: Option<String>,
    /// Device number (0..=15). The KATANA codec always addresses SysEx device ID 10H.
    #[arg(long, default_value_t = 0)]
    device: u8,
    /// Serve the reference tools and `dump`, but refuse to write to the amp.
    #[arg(long)]
    read_only: bool,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    midi_access_mcp::serve_with::<katana_core::Katana>(MidiConfig {
        input_port: cli.input_port.or_else(|| cli.port.clone()),
        output_port: cli.output_port.or(cli.port),
        device: cli.device,
        read_only: cli.read_only,
    })
}

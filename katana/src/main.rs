//! KATANA CLI entry point.
//!
//! The whole command surface — ports / identity / dump / sync / show / lint /
//! diff / schema / catalog / resolve / load — is the generic engine in
//! `midi-access-cli`, dispatched through [`katana_core::Katana`]'s [`Device`]
//! impl.
//!
//! [`Device`]: midi_access_core::Device

use std::process::ExitCode;

fn main() -> ExitCode {
    midi_access_cli::run::<katana_core::Katana>()
}

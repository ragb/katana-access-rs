//! Pure codec for the BOSS KATANA amplifier family's SysEx protocol.
//!
//! BOSS publishes no MIDI implementation for the KATANA. The parameter map is
//! BOSS TONE STUDIO for KATANA MkII's own (`address_map.js`), with value names
//! from its layout, turned into [`mk2`] by `tools/gen/gen_map.py`. The framing
//! ([`sysex`]) is shared by the family; the address map belongs to a
//! generation, picked from the identity reply by [`profile`]. Only MkII is
//! implemented; other generations are refused.
//!
//! No I/O, no threads, no MIDI backend: compiles for `wasm32-unknown-unknown`.

#![forbid(unsafe_code)]
// tsify 0.5.8 deprecates `#[tsify(into_wasm_abi, from_wasm_abi)]`; migrating
// to `tsify::Ts<T>` would change the wasm ABI the web editor relies on, so keep
// the attributes and silence the deprecation (as ir200-core does).
#![cfg_attr(feature = "tsify", allow(deprecated))]

pub mod address;
pub mod catalog;
pub mod codec;
pub mod device;
pub mod inbound;
pub mod live;
pub mod mk2;
pub mod profile;
pub mod sysex;
pub mod tsl;
pub mod yaml;

pub use address::Slot;
pub use catalog::{KATANA_CATALOGS, KatanaCatalogs};
pub use codec::CodecError;
pub use device::Katana;
pub use inbound::{InboundMessage, classify_inbound};
pub use live::{Change, describe};
pub use mk2::doc::{Patch, Setup, System};
pub use profile::{Generation, ModelProfile, ProfileError, Variant};
pub use sysex::{CMD_DT1, CMD_RQ1, Frame, KATANA_MODEL_ID, SysExError, identity_request};

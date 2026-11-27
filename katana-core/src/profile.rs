//! Model profiles: which KATANA a connected amp is, and whether this crate
//! can talk to it.
//!
//! The SysEx framing ([`crate::sysex`]) is the same across the family. What
//! differs is the address map and the value catalogs, which belong to a
//! **generation** (MkI, MkII, Gen 3), and a few features, which belong to a
//! **variant** (50 / 100 / 212 / Head / Artist …). A [`ModelProfile`] carries
//! both. Only the MkII map is implemented and verified; any other generation,
//! and any reply this table does not know, is refused rather than guessed.
//!
//! ## Identity reply
//!
//! ```text
//! F0 7E <dev> 06 02 41 33 03 <fam no ×2> <rev ×4> F7
//!                      └┬──┘             └ rev[0]: variant code
//!                       family 33 03
//! ```
//!
//! BTS (`midi_connect_controller.js`) checks the family code and picks the
//! variant from the first revision byte (`msg.slice(20, 22)`, i.e. byte 10);
//! `model_info.js` lists the MkII codes `05`–`0B`.

use std::fmt;

use thiserror::Error;

use crate::sysex::{ROLAND_ID, is_identity_reply};

/// Identity Reply family code of the KATANA MkI and MkII.
pub const KATANA_FAMILY: [u8; 2] = [0x33, 0x03];
/// Identity Reply family code of the KATANA Gen 3 (community: rawo/katana-ts
/// capture `F0 7E 10 06 02 41 07 05 00 00 06 00 00 00 F7`; it also uses another
/// model ID and address map).
pub const GEN3_FAMILY: [u8; 2] = [0x07, 0x05];
/// MkI model codes are below 5 (community: FxFloorBoard rejects `< 5` as MkI;
/// VController quotes a MkI reply with `01`).
const MK1_CODES: std::ops::Range<u8> = 0x00..0x05;

/// Editor communication level BTS for KATANA MkII expects (`7F 00 00 00`).
pub const MK2_COMMUNICATION_LEVEL: u8 = 8;

/// A KATANA generation. Each has its own address map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Generation {
    MkI,
    MkII,
    Gen3,
}

impl fmt::Display for Generation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Generation::MkI => "MkI",
            Generation::MkII => "MkII",
            Generation::Gen3 => "Gen 3",
        })
    }
}

/// A model within a generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Variant {
    K50,
    K50Ex,
    K100,
    K100_212,
    Head,
    Artist,
    ArtistHead,
    Air,
}

/// Everything that depends on which KATANA is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelProfile {
    pub generation: Generation,
    pub variant: Variant,
    /// Identity reply variant code (revision byte 0).
    pub code: u8,
    /// Model name as BTS shows it.
    pub name: &'static str,
    /// Channels per bank (A/B). PANEL is always there.
    pub channels_per_bank: u8,
    /// Has a GA-FC jack.
    pub ga_fc: bool,
    /// Has the solo delay (BTS 2.1 parameters `PRM_SOLO_DELAY_*`).
    pub solo_delay: bool,
    /// Has the power control (`SysPwrAdj`).
    pub power_control: bool,
    /// The map this crate implements fits this model and has been verified on
    /// a real amp of the generation.
    pub supported: bool,
}

const fn mk2(
    code: u8,
    variant: Variant,
    name: &'static str,
    channels_per_bank: u8,
    ga_fc: bool,
    solo_delay: bool,
    power_control: bool,
) -> ModelProfile {
    ModelProfile {
        generation: Generation::MkII,
        variant,
        code,
        name,
        channels_per_bank,
        ga_fc,
        solo_delay,
        power_control,
        supported: true,
    }
}

/// Every model the crate recognises. MkII rows are BTS 2.1's `model_info.js`.
pub static PROFILES: &[ModelProfile] = &[
    mk2(
        0x05,
        Variant::K50,
        "KATANA-50 Mk II",
        2,
        false,
        false,
        false,
    ),
    mk2(
        0x06,
        Variant::K100,
        "KATANA-100 Mk II",
        4,
        true,
        false,
        false,
    ),
    mk2(
        0x07,
        Variant::K100_212,
        "KATANA-100/212 Mk II",
        4,
        true,
        false,
        false,
    ),
    mk2(
        0x08,
        Variant::Head,
        "KATANA-HEAD Mk II",
        4,
        true,
        false,
        false,
    ),
    mk2(
        0x09,
        Variant::Artist,
        "KATANA Artist Mk II",
        4,
        true,
        true,
        true,
    ),
    mk2(
        0x0A,
        Variant::K50Ex,
        "KATANA-50 Mk II EX",
        4,
        true,
        false,
        false,
    ),
    mk2(
        0x0B,
        Variant::ArtistHead,
        "KATANA Artist Mk II HEAD",
        4,
        true,
        true,
        true,
    ),
];

/// Why an identity reply was not accepted.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum ProfileError {
    #[error("not a Universal Identity Reply")]
    NotIdentityReply,
    #[error("not a BOSS KATANA (identity reply {0})")]
    NotKatana(String),
    #[error(
        "unknown KATANA model code {code:#04x} (identity reply {reply}); refusing to guess its address map"
    )]
    UnknownModel { code: u8, reply: String },
    #[error("{0} is a KATANA {1}, which this version does not support (only MkII)")]
    Unsupported(&'static str, Generation),
}

fn hex(b: &[u8]) -> String {
    crate::codec::to_hex(b)
}

impl ModelProfile {
    /// The profile for a variant code, if known.
    pub fn for_code(code: u8) -> Option<&'static ModelProfile> {
        PROFILES.iter().find(|p| p.code == code)
    }

    /// Identify the amp from its Universal Identity Reply. Only supported
    /// models are returned; everything else is an error.
    ///
    /// ```
    /// use katana_core::profile::{ModelProfile, Variant};
    /// let reply = [0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0x33, 0x03,
    ///              0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0xF7];
    /// assert_eq!(ModelProfile::from_identity(&reply).unwrap().variant, Variant::K100);
    /// ```
    pub fn from_identity(reply: &[u8]) -> Result<&'static ModelProfile, ProfileError> {
        if !is_identity_reply(reply) {
            return Err(ProfileError::NotIdentityReply);
        }
        if reply.len() >= 12 && reply[5] == ROLAND_ID && reply[6..8] == GEN3_FAMILY {
            return Err(ProfileError::Unsupported("This KATANA", Generation::Gen3));
        }
        if reply.len() < 12 || reply[5] != ROLAND_ID || reply[6..8] != KATANA_FAMILY {
            return Err(ProfileError::NotKatana(hex(reply)));
        }
        let code = reply[10];
        if MK1_CODES.contains(&code) {
            return Err(ProfileError::Unsupported("This KATANA", Generation::MkI));
        }
        let p = Self::for_code(code).ok_or_else(|| ProfileError::UnknownModel {
            code,
            reply: hex(reply),
        })?;
        if !p.supported {
            return Err(ProfileError::Unsupported(p.name, p.generation));
        }
        Ok(p)
    }

    /// Whether `slot` exists on this model (the 50 MkII has two channels per
    /// bank).
    pub fn has_slot(&self, slot: crate::address::Slot) -> bool {
        use crate::address::Slot;
        match slot {
            Slot::Panel => true,
            Slot::A(n) | Slot::B(n) => n <= self.channels_per_bank,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::Slot;

    fn reply(code: u8) -> Vec<u8> {
        vec![
            0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0x33, 0x03, 0x00, 0x00, code, 0x00, 0x00, 0x00,
            0xF7,
        ]
    }

    #[test]
    fn mk2_variants() {
        let p = ModelProfile::from_identity(&reply(0x06)).unwrap();
        assert_eq!(p.name, "KATANA-100 Mk II");
        assert_eq!(p.generation, Generation::MkII);
        assert!(p.has_slot(Slot::B(4)));
        let p50 = ModelProfile::from_identity(&reply(0x05)).unwrap();
        assert!(!p50.ga_fc);
        assert!(p50.has_slot(Slot::A(2)) && !p50.has_slot(Slot::A(3)));
        for p in PROFILES {
            assert_eq!(ModelProfile::from_identity(&reply(p.code)).unwrap(), p);
        }
    }

    #[test]
    fn other_generations_are_refused_by_name() {
        assert_eq!(
            ModelProfile::from_identity(&reply(0x01)),
            Err(ProfileError::Unsupported("This KATANA", Generation::MkI))
        );
        let gen3 = [
            0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0x07, 0x05, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00,
            0xF7,
        ];
        assert_eq!(
            ModelProfile::from_identity(&gen3),
            Err(ProfileError::Unsupported("This KATANA", Generation::Gen3))
        );
    }

    #[test]
    fn unknown_and_foreign_replies_are_refused() {
        assert!(matches!(
            ModelProfile::from_identity(&reply(0x0C)),
            Err(ProfileError::UnknownModel { code: 0x0C, .. })
        ));
        let mut ir200 = reply(0);
        ir200[6] = 0x06;
        ir200[7] = 0x04;
        assert!(matches!(
            ModelProfile::from_identity(&ir200),
            Err(ProfileError::NotKatana(_))
        ));
        assert_eq!(
            ModelProfile::from_identity(&[0xF0, 0x41, 0xF7]),
            Err(ProfileError::NotIdentityReply)
        );
    }
}

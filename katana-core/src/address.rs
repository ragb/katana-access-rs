//! KATANA MkII address space (BTS `address_map.js`, `address_const.js`).
//!
//! | Address | Area |
//! |---|---|
//! | `00 00 00 00` … `00 02 00 1C` | System: USB, global EQ, tone shapes, line out, GA-FC, MIDI |
//! | `00 01 00 00` | Current channel (BTS `CURRENT_PATCH_NUMBER`): the `setup` area |
//! | `10 00 00 00` + n × `00 01 00 00` | Stored patches: n = 0 PANEL, 1–4 A CH1–4, 5–8 B CH1–4 |
//! | `60 00 00 00` | Temporary patch (the edit buffer) |
//! | `7F 00 00 00` … | Commands: editor mode, running mode, patch select/write, panel buttons |
//!
//! Roland addresses are four **7-bit** bytes: a 28-bit big-endian value that
//! carries at `0x80`. All offset arithmetic goes through [`to_u28`] /
//! [`from_u28`] (BTS's `nibble()` / `_7bitize()`).

/// The system area's first block.
pub const SYSTEM_BASE: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
/// Current channel (`PATCH NUM`, two 7-bit bytes, 0 = PANEL … 8 = B CH4).
pub const SETUP_BASE: [u8; 4] = [0x00, 0x01, 0x00, 0x00];
/// Stored patch 0 (PANEL).
pub const USER_PATCH_BASE: [u8; 4] = [0x10, 0x00, 0x00, 0x00];
/// Stride between stored patches.
pub const USER_PATCH_STRIDE: [u8; 4] = [0x00, 0x01, 0x00, 0x00];
/// Number of stored patches (PANEL + 2 banks × 4 channels).
pub const USER_PATCH_COUNT: u8 = 9;
/// Temporary patch (edit buffer).
pub const TEMPORARY_BASE: [u8; 4] = [0x60, 0x00, 0x00, 0x00];

/// Editor communication level (RQ1, size 1). BTS expects `8`.
pub const CMD_COMM_LEVEL: [u8; 4] = [0x7F, 0x00, 0x00, 0x00];
/// Editor communication mode (DT1 `01` on, `00` off).
pub const CMD_COMM_MODE: [u8; 4] = [0x7F, 0x00, 0x00, 0x01];
/// Running mode. Never write it.
pub const CMD_RUNNING_MODE: [u8; 4] = [0x7F, 0x00, 0x00, 0x02];
/// Editor communication revision.
pub const CMD_COMM_REVISION: [u8; 4] = [0x7F, 0x00, 0x00, 0x03];
/// Patch select (BTS `PATCH_SELECT`).
pub const CMD_PATCH_SELECT: [u8; 4] = [0x7F, 0x00, 0x01, 0x00];
/// Patch write: store the temporary patch to a channel.
pub const CMD_PATCH_WRITE: [u8; 4] = [0x7F, 0x00, 0x01, 0x04];
/// Clear the temporary patch.
pub const CMD_PATCH_TEMP_CLEAR: [u8; 4] = [0x7F, 0x01, 0x00, 0x03];
/// Panel buttons (`7F 01 01 00` amp variation … `7F 01 01 07` delay 2 tap).
pub const CMD_PANEL_BUTTONS: [u8; 4] = [0x7F, 0x01, 0x01, 0x00];
/// Amp-in slave mode status (read-only for us).
pub const STATUS_AMP_IN_SLAVE: [u8; 4] = [0x7F, 0x01, 0x02, 0x01];
/// GA-FC connection type (BTS reads it after connecting).
pub const STATUS_GAFC_TYPE: [u8; 4] = [0x7F, 0x01, 0x02, 0x02];

/// Pack a 4-byte Roland address into its 28-bit value (7 bits per byte).
pub fn to_u28(addr: [u8; 4]) -> u32 {
    ((addr[0] as u32 & 0x7F) << 21)
        | ((addr[1] as u32 & 0x7F) << 14)
        | ((addr[2] as u32 & 0x7F) << 7)
        | (addr[3] as u32 & 0x7F)
}

/// Unpack a 28-bit value into a 4-byte Roland address.
pub fn from_u28(v: u32) -> [u8; 4] {
    [
        ((v >> 21) & 0x7F) as u8,
        ((v >> 14) & 0x7F) as u8,
        ((v >> 7) & 0x7F) as u8,
        (v & 0x7F) as u8,
    ]
}

/// Add an offset to a base address with 7-bit carry.
pub fn add_offset(base: [u8; 4], offset: [u8; 4]) -> [u8; 4] {
    from_u28(to_u28(base) + to_u28(offset))
}

/// A byte count as RQ1's 4-byte, 7-bit size field.
pub fn size_field(n: usize) -> [u8; 4] {
    from_u28(n as u32)
}

/// A stored patch: the PANEL memory or a channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    /// What the amp plays with the PANEL button lit (stored patch 0).
    Panel,
    /// Bank A channel 1–4.
    A(u8),
    /// Bank B channel 1–4.
    B(u8),
}

impl Slot {
    /// Every slot, in stored order.
    pub const ALL: [Slot; 9] = [
        Slot::Panel,
        Slot::A(1),
        Slot::A(2),
        Slot::A(3),
        Slot::A(4),
        Slot::B(1),
        Slot::B(2),
        Slot::B(3),
        Slot::B(4),
    ];

    /// Stored index 0–8 (also the `setup` channel number).
    pub fn index(self) -> u8 {
        match self {
            Slot::Panel => 0,
            Slot::A(n) => n,
            Slot::B(n) => 4 + n,
        }
    }

    pub fn from_index(i: u8) -> Option<Self> {
        Self::ALL.get(i as usize).copied()
    }

    /// Area name: `panel`, `a1` … `b4`.
    pub fn area(self) -> &'static str {
        ["panel", "a1", "a2", "a3", "a4", "b1", "b2", "b3", "b4"][self.index() as usize]
    }

    /// Spoken name, as BTS shows it: `PANEL`, `A: CH1` …
    pub fn label(self) -> String {
        match self {
            Slot::Panel => "PANEL".into(),
            Slot::A(n) => format!("A: CH{n}"),
            Slot::B(n) => format!("B: CH{n}"),
        }
    }

    /// Parse `panel`, `A1`, `a:ch1`, `A CH1`, `B4` … (case-insensitive).
    pub fn parse(s: &str) -> Option<Self> {
        let t: String = s
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase()
            .replace("ch", "");
        if t == "panel" {
            return Some(Slot::Panel);
        }
        let (bank, n) = t.split_at(1.min(t.len()));
        let n: u8 = n.parse().ok().filter(|n| (1..=4).contains(n))?;
        match bank {
            "a" => Some(Slot::A(n)),
            "b" => Some(Slot::B(n)),
            _ => None,
        }
    }

    /// Base address of the stored patch.
    pub fn base(self) -> [u8; 4] {
        from_u28(to_u28(USER_PATCH_BASE) + self.index() as u32 * to_u28(USER_PATCH_STRIDE))
    }
}

/// Top-level partition of the address space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressSpace {
    System,
    /// The current channel number.
    Setup,
    /// A stored patch.
    Stored(Slot),
    /// The temporary patch.
    Temporary,
    Command,
    Unknown,
}

impl AddressSpace {
    pub fn classify(addr: [u8; 4]) -> Self {
        match addr {
            [0x00, 0x01, ..] => Self::Setup,
            [0x00, ..] => Self::System,
            [0x10, n, ..] if n < USER_PATCH_COUNT => {
                Slot::from_index(n).map_or(Self::Unknown, Self::Stored)
            }
            [0x60, ..] => Self::Temporary,
            [0x7F, ..] => Self::Command,
            _ => Self::Unknown,
        }
    }

    /// The patch base for patch spaces.
    pub fn patch_base(self) -> Option<[u8; 4]> {
        match self {
            Self::Temporary => Some(TEMPORARY_BASE),
            Self::Stored(s) => Some(s.base()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u28_round_trips() {
        for a in [
            [0, 0, 0, 0],
            [0x7F, 0x7F, 0x7F, 0x7F],
            [0x60, 0x00, 0x0F, 0x40],
        ] {
            assert_eq!(from_u28(to_u28(a)), a);
        }
        assert_eq!(
            add_offset([0x60, 0, 0x7F, 0x7F], [0, 0, 0, 1]),
            [0x60, 1, 0, 0]
        );
    }

    #[test]
    fn slots_match_bts_root_list() {
        // BTS root: UserPatch(1) 10000000 … UserPatch(9) 10080000.
        assert_eq!(Slot::Panel.base(), [0x10, 0, 0, 0]);
        assert_eq!(Slot::A(1).base(), [0x10, 1, 0, 0]);
        assert_eq!(Slot::B(4).base(), [0x10, 8, 0, 0]);
        for s in Slot::ALL {
            assert_eq!(Slot::parse(s.area()), Some(s));
            assert_eq!(Slot::parse(&s.label()), Some(s));
            assert_eq!(AddressSpace::classify(s.base()), AddressSpace::Stored(s));
        }
        assert_eq!(Slot::parse("A:CH3"), Some(Slot::A(3)));
        assert_eq!(Slot::parse("b 2"), Some(Slot::B(2)));
        assert_eq!(Slot::parse("c1"), None);
        assert_eq!(Slot::parse("a5"), None);
        assert_eq!(Slot::parse(""), None);
    }

    #[test]
    fn classify() {
        assert_eq!(
            AddressSpace::classify([0x60, 0, 0x01, 0x00]),
            AddressSpace::Temporary
        );
        assert_eq!(AddressSpace::classify(SETUP_BASE), AddressSpace::Setup);
        assert_eq!(
            AddressSpace::classify([0, 0, 0, 0x10]),
            AddressSpace::System
        );
        assert_eq!(AddressSpace::classify([0, 2, 0, 0]), AddressSpace::System);
        assert_eq!(AddressSpace::classify(CMD_COMM_MODE), AddressSpace::Command);
        assert_eq!(
            AddressSpace::classify([0x10, 9, 0, 0]),
            AddressSpace::Unknown
        );
    }

    #[test]
    fn size_field_is_7bit() {
        assert_eq!(size_field(225), [0, 0, 0x01, 0x61]);
    }
}

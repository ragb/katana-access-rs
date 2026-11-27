//! Roland SysEx framing for the KATANA.
//!
//! ```text
//! F0 41 [dev] 00 00 00 33 [cmd] [a a a a] [data …] [chk] F7
//!       │     └ model ID   └ 11 = RQ1, 12 = DT1
//!       └ device ID: 10 by default; 7F = broadcast
//! ```
//!
//! Checksum: the Roland standard over address + data. The framing does not
//! depend on the model generation; what differs between generations is the
//! address map, held by a [`crate::profile::ModelProfile`].
//!
//! Source: BTS `product_setting.js` (model ID `00000033`, device ID `10`) and
//! `midi_controller.js` (framing, checksum).

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const SYSEX_START: u8 = 0xF0;
pub const SYSEX_END: u8 = 0xF7;
pub const ROLAND_ID: u8 = 0x41;

/// 4-byte Roland model ID of the KATANA (MkI and MkII).
pub const KATANA_MODEL_ID: [u8; 4] = [0x00, 0x00, 0x00, 0x33];

/// Data Set 1: write.
pub const CMD_DT1: u8 = 0x12;
/// Data Request 1: read.
pub const CMD_RQ1: u8 = 0x11;

/// The device ID a stock KATANA answers on: `00` (verified on a KATANA-100
/// MkII, which reports `00` in its identity reply and ignores RQ1s sent to
/// `10`). It also answers [`DEVICE_ID_BROADCAST`].
pub const DEVICE_ID_DEFAULT: u8 = 0x00;
/// Broadcast device ID.
pub const DEVICE_ID_BROADCAST: u8 = 0x7F;

/// F0 41 dev [4 model] cmd [4 addr] chk F7.
const MIN_FRAME_LEN: usize = 14;
const CMD_INDEX: usize = 7;
const ADDR_INDEX: usize = 8;

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum SysExError {
    #[error("frame too short ({0} bytes, need at least {MIN_FRAME_LEN})")]
    TooShort(usize),
    #[error("missing F0 start")]
    MissingStart,
    #[error("missing F7 end")]
    MissingEnd,
    #[error("not a Roland frame (manufacturer id {0:#04x})")]
    NotRoland(u8),
    #[error("invalid device id {0:#04x}")]
    InvalidDeviceId(u8),
    #[error("wrong model id (expected KATANA {KATANA_MODEL_ID:02x?})")]
    WrongModel,
    #[error("unknown command byte {0:#04x}")]
    UnknownCommand(u8),
    #[error("checksum mismatch: expected {expected:#04x}, got {actual:#04x}")]
    ChecksumMismatch { expected: u8, actual: u8 },
    #[error("data byte out of range (>= 0x80) at index {0}")]
    DataByteOutOfRange(usize),
}

/// Roland checksum over address + data.
pub fn checksum(addr_and_data: &[u8]) -> u8 {
    midi_access_core::codec::checksum(addr_and_data)
}

/// A decoded Roland frame to or from the KATANA. For RQ1, `data` is the 4-byte
/// size field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    pub device_id: u8,
    pub command: u8,
    pub address: [u8; 4],
    pub data: Vec<u8>,
}

impl Frame {
    /// A DT1 frame.
    ///
    /// ```
    /// use katana_core::Frame;
    /// // Editor communication mode on: DT1 7F 00 00 01 = 01.
    /// let f = Frame::data_set(0x10, [0x7F, 0x00, 0x00, 0x01], vec![0x01]).encode();
    /// assert_eq!(
    ///     f,
    ///     vec![0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x33, 0x12,
    ///          0x7F, 0x00, 0x00, 0x01, 0x01, 0x7F, 0xF7]
    /// );
    /// ```
    pub fn data_set(device_id: u8, address: [u8; 4], data: Vec<u8>) -> Self {
        Self {
            device_id,
            command: CMD_DT1,
            address,
            data,
        }
    }

    /// An RQ1 frame for `size` (4-byte, 7-bit) bytes at `address`.
    pub fn data_request(device_id: u8, address: [u8; 4], size: [u8; 4]) -> Self {
        Self {
            device_id,
            command: CMD_RQ1,
            address,
            data: size.to_vec(),
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(MIN_FRAME_LEN + self.data.len());
        buf.push(SYSEX_START);
        buf.push(ROLAND_ID);
        buf.push(self.device_id);
        buf.extend_from_slice(&KATANA_MODEL_ID);
        buf.push(self.command);
        buf.extend_from_slice(&self.address);
        buf.extend_from_slice(&self.data);
        let mut ck = self.address.to_vec();
        ck.extend_from_slice(&self.data);
        buf.push(checksum(&ck));
        buf.push(SYSEX_END);
        buf
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, SysExError> {
        if bytes.len() < MIN_FRAME_LEN {
            return Err(SysExError::TooShort(bytes.len()));
        }
        if bytes[0] != SYSEX_START {
            return Err(SysExError::MissingStart);
        }
        if *bytes.last().unwrap() != SYSEX_END {
            return Err(SysExError::MissingEnd);
        }
        if bytes[1] != ROLAND_ID {
            return Err(SysExError::NotRoland(bytes[1]));
        }
        let device_id = bytes[2];
        if device_id > 0x1F && device_id != DEVICE_ID_BROADCAST {
            return Err(SysExError::InvalidDeviceId(device_id));
        }
        if bytes[3..7] != KATANA_MODEL_ID {
            return Err(SysExError::WrongModel);
        }
        let command = bytes[CMD_INDEX];
        if command != CMD_DT1 && command != CMD_RQ1 {
            return Err(SysExError::UnknownCommand(command));
        }
        let address: [u8; 4] = bytes[ADDR_INDEX..ADDR_INDEX + 4].try_into().unwrap();
        let end = bytes.len() - 2;
        let data = bytes[ADDR_INDEX + 4..end].to_vec();
        if let Some(i) = data.iter().position(|&b| b >= 0x80) {
            return Err(SysExError::DataByteOutOfRange(i));
        }
        let mut ck = address.to_vec();
        ck.extend_from_slice(&data);
        let actual = checksum(&ck);
        if bytes[end] != actual {
            return Err(SysExError::ChecksumMismatch {
                expected: bytes[end],
                actual,
            });
        }
        Ok(Self {
            device_id,
            command,
            address,
            data,
        })
    }
}

/// Universal Identity Request `F0 7E <dev> 06 01 F7`.
pub fn identity_request(device_id: u8) -> Vec<u8> {
    vec![0xF0, 0x7E, device_id, 0x06, 0x01, 0xF7]
}

/// Whether `bytes` is a Universal Identity Reply (`F0 7E <dev> 06 02 …`).
pub fn is_identity_reply(bytes: &[u8]) -> bool {
    bytes.len() >= 6 && bytes[0] == 0xF0 && bytes[1] == 0x7E && bytes[3] == 0x06 && bytes[4] == 0x02
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rq1_layout() {
        let f = Frame::data_request(0x10, [0x7F, 0, 0, 0], [0, 0, 0, 1]).encode();
        assert_eq!(f.len(), 18);
        assert_eq!(&f[..8], &[0xF0, 0x41, 0x10, 0, 0, 0, 0x33, 0x11]);
        // sum 0x7F + 1 = 0x80 -> checksum 0.
        assert_eq!(f[16], 0x00);
        assert_eq!(Frame::decode(&f).unwrap().data, vec![0, 0, 0, 1]);
    }

    #[test]
    fn dt1_round_trip_and_rejections() {
        let f = Frame::data_set(0x10, [0x60, 0x00, 0x00, 0x12], vec![72]);
        let mut b = f.encode();
        assert_eq!(Frame::decode(&b).unwrap(), f);
        let n = b.len();
        b[n - 2] ^= 1;
        assert!(matches!(
            Frame::decode(&b),
            Err(SysExError::ChecksumMismatch { .. })
        ));
        let mut w = f.encode();
        w[6] = 0x06;
        assert_eq!(Frame::decode(&w), Err(SysExError::WrongModel));
    }

    #[test]
    fn identity_request_and_reply_shape() {
        assert_eq!(
            identity_request(0x7F),
            vec![0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7]
        );
        assert!(is_identity_reply(&[
            0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0xF7
        ]));
        assert!(!is_identity_reply(&[0xF0, 0x41, 0x10, 0x00]));
    }
}

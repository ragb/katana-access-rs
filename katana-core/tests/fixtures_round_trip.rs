//! Round trips against real KATANA-100 MkII dumps (captured 2026-11-27 with
//! `tools/explore/katanaprobe.py read`; identity revision `06 00 00 00`,
//! editor communication level 8).
//!
//! The probe reads every block in pieces of at most 128 bytes, as BTS does, so
//! the amp's frames line up with ours. Every fixture must decode, pass the
//! typed model, and re-encode to the amp's bytes exactly.

use std::collections::BTreeMap;

use katana_core::Katana;
use katana_core::address::Slot;
use katana_core::device::{Target, canonical, dt1_frames, encode_at};
use katana_core::mk2;
use midi_access_core::Device;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// address -> data of every DT1 in a buffer.
fn by_address(bytes: &[u8]) -> BTreeMap<[u8; 4], Vec<u8>> {
    dt1_frames(bytes)
        .into_iter()
        .map(|f| (f.address, f.data))
        .collect()
}

/// Linear address -> byte of every DT1 in a buffer.
fn bytes_at(bytes: &[u8]) -> BTreeMap<u32, u8> {
    use katana_core::address::to_u28;
    let mut m = BTreeMap::new();
    for f in dt1_frames(bytes) {
        for (i, &b) in f.data.iter().enumerate() {
            m.insert(to_u28(f.address) + i as u32, b);
        }
    }
    m
}

/// Every byte we write equals the amp's byte at that address, and the only
/// bytes we leave out are `owned` many (the amp's own table).
fn assert_writes_match(ours: &[u8], amp: &[u8], owned: usize, what: &str) {
    let (ours, amp) = (bytes_at(ours), bytes_at(amp));
    for (a, b) in &ours {
        assert_eq!(amp.get(a), Some(b), "{what}: byte at {a:07X}");
    }
    assert_eq!(amp.len() - ours.len(), owned, "{what}: bytes left out");
}

/// Bytes per patch the amp keeps for itself (`Patch_1` + 0x40, 20 bytes).
const OWNED_PER_PATCH: usize = 20;

#[test]
fn setup_holds_the_current_channel() {
    let v = Katana::decode("setup", &fixture("setup.syx")).unwrap();
    // The amp was on A: CH1.
    assert_eq!(v["channel"].as_u64(), Some(1));
    let again = Katana::encode("setup", &v, 0).unwrap();
    assert_eq!(by_address(&again), by_address(&fixture("setup.syx")));
}

#[test]
fn system_round_trips_byte_exact() {
    let raw = fixture("system.syx");
    let v = Katana::decode("system", &raw).unwrap();
    canonical(Target::System, &v).unwrap();
    let again = Katana::encode("system", &v, 0).unwrap();
    assert_eq!(by_address(&again), by_address(&raw));
}

#[test]
fn temporary_patch_round_trips_byte_exact() {
    let raw = fixture("temporary.syx");
    let v = Katana::decode("edit", &raw).unwrap();
    canonical(Target::Edit, &v).unwrap();
    assert_eq!(v["name"].as_str(), Some("Classic Crunch"));
    assert_eq!(v["mod"]["fx_type"].as_u64(), Some(29)); // CHORUS
    assert_eq!(v["reverb"]["reverb_type"].as_u64(), Some(5)); // SPRING
    // The `edit` area leaves the panel status block out; with it, every
    // frame matches.
    let all = encode_at(&v, mk2::PATCH, [0x60, 0, 0, 0], 0, &[]).unwrap();
    assert_writes_match(&all, &raw, OWNED_PER_PATCH, "edit");
    let edit = by_address(&Katana::encode("edit", &v, 0).unwrap());
    assert!(!edit.contains_key(&[0x60, 0x00, 0x06, 0x50]));
    // Patch_1 (+05 40, 91 bytes) is written around the amp's table at +0x40:
    // 64 bytes, then the 7 from +0x54 (60 00 06 14).
    assert_eq!(edit[&[0x60, 0x00, 0x05, 0x40]].len(), 0x40);
    assert_eq!(edit[&[0x60, 0x00, 0x06, 0x14]].len(), 91 - 0x54);
}

/// On a channel change the amp pushes the new patch unasked: DT1s of 241
/// bytes from `60 00 00 00` to `60 00 0F 48`, skipping `60 00 07 44`–`07 7F`
/// (seen in session 1). Rebuild that push from the fixture: it must decode to
/// the same patch, alone or mixed with block-sized replies.
#[test]
fn pushed_patch_dump_decodes() {
    use katana_core::address::{from_u28, to_u28};
    use katana_core::sysex::Frame;

    let raw = fixture("temporary.syx");
    let want = Katana::decode("edit", &raw).unwrap();
    let base = to_u28([0x60, 0, 0, 0]);
    let end = to_u28([0x60, 0, 0x0F, 0x48]);
    let (hole, after) = (to_u28([0x60, 0, 0x07, 0x44]), to_u28([0x60, 0, 0x08, 0]));
    let mut span = vec![0u8; (end - base) as usize];
    for f in dt1_frames(&raw) {
        let at = (to_u28(f.address) - base) as usize;
        span[at..at + f.data.len()].copy_from_slice(&f.data);
    }
    let mut push = Vec::new();
    for (lo, hi) in [(base, hole), (after, end)] {
        let mut a = lo;
        while a < hi {
            let n = (hi - a).min(241);
            let d = span[(a - base) as usize..(a - base + n) as usize].to_vec();
            push.extend(Frame::data_set(0, from_u28(a), d).encode());
            a += n;
        }
    }
    assert_eq!(Katana::decode("edit", &push).unwrap(), want);
    let mut mixed = raw.clone();
    mixed.extend(&push);
    assert_eq!(Katana::decode("edit", &mixed).unwrap(), want);
}

#[test]
fn stored_patches_decode_and_round_trip() {
    // Names as the amp showed them (factory sounds of this unit).
    let expect = [
        (Slot::Panel, "KATANA Mk2"),
        (Slot::A(1), "Classic Crunch"),
        (Slot::A(2), "KATANA Mk2"),
        (Slot::A(3), "Classic Crunch"),
        (Slot::A(4), "Classic Crunch"),
        (Slot::B(1), "Echo Crunch"),
        (Slot::B(2), "Modern Lead"),
        (Slot::B(3), "Vintage Clean"),
        (Slot::B(4), "Modern Power"),
    ];
    for (slot, name) in expect {
        let raw = fixture(&format!("patch-{}.syx", slot.area()));
        let v =
            Katana::decode(slot.area(), &raw).unwrap_or_else(|e| panic!("{}: {e}", slot.area()));
        canonical(Target::Stored(slot), &v).unwrap();
        assert_eq!(v["name"].as_str(), Some(name), "{}", slot.area());
        let again = encode_at(&v, mk2::PATCH, slot.base(), 0, &[]).unwrap();
        assert_writes_match(&again, &raw, OWNED_PER_PATCH, slot.area());
        // `--verify` decodes what was sent: our writes decode on their own.
        assert_eq!(Katana::decode(slot.area(), &again).unwrap(), v);
    }
    // A stored patch is not readable at another slot's address.
    assert!(Katana::decode("a2", &fixture("patch-a1.syx")).is_err());
}

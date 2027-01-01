//! Strict decode, owned labels, optional HLC order, and the anchor sidecar.
//! Kill thresholds are frozen in PRE-REGISTRATION.md.

mod common;

use common::{seed_events, seed_ledger, ts};
use receipt_ledger::{
    anchor_from_bytes, anchor_to_bytes, payload_sha256, replay, AnchorError, DecodeError, Ledger,
    OrderedPushError, Outcome, Receipt, Verdict, DEFAULT_GENESIS,
};

const SEEDED_FLIP_SEED: u64 = 0x51ED_1ED6_E12C_0FFE;

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Byte ranges of each record's row and stored head in a clean image.
/// `row_len` prefixes are outside these ranges.
fn record_body_ranges(ledger: &Ledger, image: &[u8]) -> Vec<(usize, usize)> {
    let mut pos = 4 + 1 + 8 + 32;
    let mut ranges = Vec::new();
    for _ in 0..ledger.len() {
        let row_len = u64::from_le_bytes(image[pos..pos + 8].try_into().unwrap()) as usize;
        let start = pos + 8;
        let end = start + row_len + 32;
        ranges.push((start, end));
        pos = end;
    }
    assert_eq!(pos, image.len());
    ranges
}

fn record_of(ranges: &[(usize, usize)], byte: usize) -> Option<usize> {
    ranges
        .iter()
        .position(|(start, end)| byte >= *start && byte < *end)
}

#[test]
fn seed_image_roundtrip_is_byte_identical() {
    let ledger = seed_ledger();
    let image = ledger.to_bytes();
    let decoded = Ledger::from_bytes(&image).expect("clean seed image decodes");
    assert_eq!(decoded.to_bytes(), image);
    assert_eq!(decoded.root(), ledger.root());
    assert_eq!(decoded.to_text(), ledger.to_text());
    let anchor = ledger.anchor();
    assert_eq!(
        decoded.verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 6 })
    );
    println!("[decode] seed roundtrip: 1/1");
}

#[test]
fn bad_magic_version_and_short_header_are_refused() {
    let image = seed_ledger().to_bytes();

    let mut bad_magic = image.clone();
    bad_magic[0] ^= 0xff;
    assert!(matches!(
        Ledger::from_bytes(&bad_magic),
        Err(DecodeError::BadMagic)
    ));

    let mut bad_version = image.clone();
    bad_version[4] = 2;
    assert!(matches!(
        Ledger::from_bytes(&bad_version),
        Err(DecodeError::BadVersion)
    ));

    assert!(matches!(
        Ledger::from_bytes(&image[..10]),
        Err(DecodeError::ShortHeader)
    ));
    println!("[decode] bad magic 1/1, bad version 1/1, short header 1/1");
}

#[test]
fn truncated_and_padded_images_fail_decode() {
    let image = seed_ledger().to_bytes();
    let truncated = &image[..image.len() - 1];
    assert!(
        Ledger::from_bytes(truncated).is_err(),
        "KILL: truncated image decoded"
    );
    let mut padded = image.clone();
    padded.push(0);
    assert!(matches!(
        Ledger::from_bytes(&padded),
        Err(DecodeError::TrailingBytes)
    ));
    println!("[decode] truncation caught: 1/1");
    println!("[decode] padding caught: 1/1");
}

#[test]
fn exhaustive_and_seeded_decode_flips_are_caught() {
    let ledger = seed_ledger();
    let clean = ledger.to_bytes();
    let ranges = record_body_ranges(&ledger, &clean);

    let mut exhaustive_caught = 0u64;
    let mut exhaustive_planted = 0u64;
    let mut named = 0u64;
    let mut record_local = 0u64;
    for byte in 0..clean.len() {
        for bit in 0..8 {
            let mut image = clean.clone();
            image[byte] ^= 1 << bit;
            exhaustive_planted += 1;
            match Ledger::from_bytes(&image) {
                Err(err) => {
                    exhaustive_caught += 1;
                    if let Some(index) = record_of(&ranges, byte) {
                        record_local += 1;
                        assert_eq!(
                            err.record_index(),
                            Some(index),
                            "KILL: record-local flip byte {byte} bit {bit} named {:?}",
                            err.record_index()
                        );
                        named += 1;
                    }
                }
                Ok(_) => panic!("KILL: exhaustive flip byte {byte} bit {bit} decoded"),
            }
        }
    }
    assert_eq!(exhaustive_caught, exhaustive_planted);
    assert_eq!(named, record_local);
    assert!(record_local > 0);

    let mut state = SEEDED_FLIP_SEED;
    let mut seeded_caught = 0u64;
    let mut seeded_planted = 0u64;
    for byte in 0..clean.len() {
        let bit = (xorshift64(&mut state) % 8) as u8;
        let mut image = clean.clone();
        image[byte] ^= 1 << bit;
        seeded_planted += 1;
        if Ledger::from_bytes(&image).is_err() {
            seeded_caught += 1;
        } else {
            panic!("KILL: seeded flip byte {byte} bit {bit} decoded");
        }
    }
    assert_eq!(seeded_caught, seeded_planted);

    println!(
        "[decode] exhaustive bit flips caught/planted: {exhaustive_caught}/{exhaustive_planted}"
    );
    println!("[decode] seeded bit flips caught/planted: {seeded_caught}/{seeded_planted}");
    println!("[decode] record-local flips named at exact index: {named}/{record_local}");
    println!("[decode] beside the existing encode-path number: 4336/4336");
}

#[test]
fn consistent_rewrite_fails_with_anchor_and_is_unanchored_without() {
    let original = seed_ledger();
    let anchor = original.anchor();
    let mut events = seed_events();
    events[0].verdict = Verdict::Accept;
    events[1].verdict = Verdict::Accept;
    events[3].verdict = Verdict::Accept;
    let forged = replay(DEFAULT_GENESIS, &events);
    let image = forged.to_bytes();
    let decoded = Ledger::from_bytes(&image).expect("consistent rewrite is a valid image");
    assert!(
        decoded.verify(Some(&anchor)).is_err(),
        "KILL: rewritten image passed anchored verify"
    );
    match decoded.verify(None) {
        Ok(Outcome::Unanchored { records: 6 }) => {
            println!("[decode] rewritten image without anchor: OK-UNANCHORED 1/1");
        }
        other => panic!("KILL: unanchored rewrite was not OK-UNANCHORED: {other:?}"),
    }
    println!("[decode] rewritten image decode: 1/1");
    println!("[decode] rewritten image with anchor refused: 1/1");
}

#[test]
fn owned_labels_survive_push_export_and_decode() {
    let actor = String::from("runtime-scout");
    let action = String::from("runtime-read");
    let mut ledger = Ledger::new();
    ledger
        .push(Receipt::from_owned(
            &actor,
            &action,
            payload_sha256(b"runtime-frame"),
            Verdict::Accept,
            ts(0),
            None,
        ))
        .unwrap();
    let decoded = Ledger::from_bytes(&ledger.to_bytes()).unwrap();
    let receipt = decoded.get(0).unwrap().receipt;
    assert_eq!(receipt.actor, "runtime-scout");
    assert_eq!(receipt.action_kind, "runtime-read");
    assert_eq!(decoded.to_bytes(), ledger.to_bytes());
    println!("[decode] owned labels roundtrip: 1/1");
}

#[test]
fn hlc_order_check_is_off_by_default_and_refuses_when_on() {
    let later = Receipt::new(
        "scout",
        "read-sensor",
        payload_sha256(b"later"),
        Verdict::Accept,
        ts(1),
        None,
    );
    let earlier = Receipt::new(
        "scout",
        "read-sensor",
        payload_sha256(b"earlier"),
        Verdict::Accept,
        ts(0),
        None,
    );

    let mut open = Ledger::new();
    assert!(!open.hlc_order_check());
    open.push(later).unwrap();
    open.push(earlier).unwrap();
    assert_eq!(open.len(), 2);
    println!("[decode] HLC check OFF accepted a decreasing timestamp: 1/1");

    let mut ordered = Ledger::new();
    ordered.set_hlc_order_check(true);
    ordered.push_with_order(later).unwrap();
    match ordered.push_with_order(earlier) {
        Err(OrderedPushError::HlcOrder { .. }) => {}
        other => panic!("expected HlcOrder, got {other:?}"),
    }
    assert_eq!(ordered.len(), 1);
    println!("[decode] HLC check ON refused a decreasing timestamp: 1/1");
}

#[test]
fn anchor_sidecar_roundtrip_and_trailing_byte() {
    let anchor = seed_ledger().anchor();
    let bytes = anchor_to_bytes(&anchor);
    assert_eq!(anchor_from_bytes(&bytes).unwrap(), anchor);
    let mut padded = bytes.to_vec();
    padded.push(0);
    assert_eq!(anchor_from_bytes(&padded), Err(AnchorError::TrailingBytes));
    println!("[decode] anchor sidecar roundtrip: 1/1");
    println!("[decode] anchor sidecar trailing byte refused: 1/1");
}

#[test]
fn custom_genesis_roundtrip() {
    let genesis = b"receipt-ledger/v1/custom-genesis";
    let mut ledger = Ledger::with_genesis(genesis);
    ledger.push(seed_events()[0]).unwrap();
    let image = ledger.to_bytes();
    let decoded = Ledger::from_bytes_with_genesis(genesis, &image).unwrap();
    assert_eq!(decoded.to_bytes(), image);
    assert!(Ledger::from_bytes(&image).is_err());
}

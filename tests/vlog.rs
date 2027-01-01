//! Verdict-log plants. V1–V4 and V6 stay the 0.2.1 plants.
//! V5 follows PRE-REGISTRATION-0.2.2.md: empty ledger status `not_run`.
//!
//! The 0.2.0 suite stays in the existing test files and is not edited here.

mod common;

use common::{seed_events, seed_ledger};
use receipt_ledger::{
    reemit_verdict_log, replay, rfc3339_from_ms, Ledger, Verdict, DEFAULT_GENESIS, TARGET_SCHEMA,
};

const PREREG_0_2_1_SHA256: &str =
    "918ec283482bf35f78696cb72d74450bb339cd492fbd612957d8e8ef1ee70107";
const PREREG_0_2_2_SHA256: &str =
    "c5440bfe1da2a58f9255465ca93c5b91ad9b8cc50926f83c3d6a5f9da7001df3";

fn run_line(stream: &str) -> &str {
    stream.lines().next().expect("run line")
}

fn record_line(stream: &str, index: usize) -> &str {
    stream.lines().nth(index + 1).expect("record line")
}

#[test]
fn preregistration_hash_is_unchanged() {
    let bytes = std::fs::read("PRE-REGISTRATION-0.2.1.md").expect("PRE-REGISTRATION-0.2.1.md");
    let digest = receipt_ledger::payload_sha256(&bytes);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, PREREG_0_2_1_SHA256);
    let recorded = std::fs::read_to_string("PRE-REGISTRATION-0.2.1.sha256").expect("sha256 file");
    assert!(recorded.starts_with(PREREG_0_2_1_SHA256));

    let bytes = std::fs::read("PRE-REGISTRATION-0.2.2.md").expect("PRE-REGISTRATION-0.2.2.md");
    let digest = receipt_ledger::payload_sha256(&bytes);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, PREREG_0_2_2_SHA256);
    let recorded = std::fs::read_to_string("PRE-REGISTRATION-0.2.2.sha256").expect("sha256 file");
    assert!(recorded.starts_with(PREREG_0_2_2_SHA256));
}

#[test]
fn rfc3339_known_vectors() {
    assert_eq!(rfc3339_from_ms(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339_from_ms(1_700_000_000_000), "2023-11-14T22:13:20Z");
    assert_eq!(rfc3339_from_ms(1_709_164_800_000), "2024-02-29T00:00:00Z");
}

#[test]
fn v1_two_emits_are_byte_identical_and_unanchored_is_not_pass() {
    assert_eq!(TARGET_SCHEMA, "verdict-log/run/v1");
    let ledger = seed_ledger();
    let anchor = ledger.anchor();

    let a1 = ledger.verdict_log_stream(Some(&anchor));
    let a2 = ledger.verdict_log_stream(Some(&anchor));
    assert_eq!(a1, a2);
    let anchored = run_line(&a1);
    assert!(anchored.contains("\"status\":\"pass\""), "{anchored}");
    assert!(anchored.contains("\"cause\":null"), "{anchored}");
    assert!(anchored.contains("6/6"), "{anchored}");
    assert!(!anchored.contains("OK-UNANCHORED"), "{anchored}");

    let u1 = ledger.verdict_log_stream(None);
    let u2 = ledger.verdict_log_stream(None);
    assert_eq!(u1, u2);
    let unanchored = run_line(&u1);
    assert!(
        unanchored.contains("\"status\":\"no_verdict\""),
        "{unanchored}"
    );
    assert!(unanchored.contains("OK-UNANCHORED"), "{unanchored}");
    assert!(
        !unanchored.contains("\"status\":\"pass\""),
        "unanchored run must not pass: {unanchored}"
    );
    assert_eq!(a1.lines().count(), 7);
    assert_eq!(u1.lines().count(), 7);
    println!("[v1] anchored two-run identical: 1/1");
    println!("[v1] unanchored two-run identical: 1/1");
    println!("[v1] unanchored run not pass: 1/1");
}

#[test]
fn v2_emitted_stream_reparses_byte_identical() {
    let ledger = seed_ledger();
    let anchor = ledger.anchor();
    let streams = [
        ledger.verdict_log_stream(Some(&anchor)),
        ledger.verdict_log_stream(None),
    ];
    let mut identical = 0u64;
    for stream in &streams {
        let again = reemit_verdict_log(stream).expect("canonical stream re-emits");
        assert_eq!(&again, stream);
        identical += 1;
    }
    println!("[v2] identical/streams {identical}/{}", streams.len());
    assert_eq!(identical, streams.len() as u64);
}

#[test]
fn v3_tampered_record_is_named_at_its_exact_index() {
    let original = seed_ledger();
    let anchor = original.anchor();
    let mut named = 0u64;
    for index in 0..original.len() {
        let mut ledger = seed_ledger();
        ledger.get_mut(index).unwrap().receipt.payload_digest[0] ^= 0x01;
        let stream = ledger.verdict_log_stream(Some(&anchor));
        let run = run_line(&stream);
        let record = record_line(&stream, index);
        let needle = format!("record {index}");
        assert!(
            run.contains("\"status\":\"no_verdict\""),
            "V3 run must not pass at {index}: {run}"
        );
        assert!(
            run.contains(&needle),
            "V3 run must name record {index}: {run}"
        );
        assert!(
            record.contains(&needle),
            "V3 receipt line must name record {index}: {record}"
        );
        assert!(
            record.contains("\"status\":\"no_verdict\""),
            "V3 receipt line {index} must not pass: {record}"
        );
        for later in (index + 1)..original.len() {
            let line = record_line(&stream, later);
            assert!(
                !line.contains("\"status\":\"pass\""),
                "V3 later record {later} must not pass after fault at {index}: {line}"
            );
        }
        named += 1;
    }
    println!("[v3] named/planted {named}/{}", original.len());
    assert_eq!(named, original.len() as u64);
}

#[test]
fn v4_consistent_rewrite_is_not_pass() {
    let original = seed_ledger();
    let anchor = original.anchor();
    let mut events = seed_events();
    events[0].verdict = Verdict::Accept;
    events[1].verdict = Verdict::Accept;
    events[3].verdict = Verdict::Accept;
    let rewritten = replay(DEFAULT_GENESIS, &events);

    let with = rewritten.verdict_log_stream(Some(&anchor));
    let with_run = run_line(&with);
    assert!(with_run.contains("\"status\":\"no_verdict\""), "{with_run}");
    assert!(!with_run.contains("\"status\":\"pass\""), "{with_run}");

    let without = rewritten.verdict_log_stream(None);
    let without_run = run_line(&without);
    assert!(without_run.contains("OK-UNANCHORED"), "{without_run}");
    assert!(
        !without_run.contains("\"status\":\"pass\""),
        "{without_run}"
    );
    println!("[v4] rewrite with anchor not pass: 1/1");
    println!("[v4] rewrite without anchor OK-UNANCHORED and not pass: 1/1");
}

#[test]
fn v5_empty_ledger_is_not_run() {
    let ledger = Ledger::new();
    let stream = ledger.verdict_log_stream(None);
    assert_eq!(stream.lines().count(), 1);
    let run = run_line(&stream);
    assert!(run.contains("\"status\":\"not_run\""), "{run}");
    assert!(run.contains("\"cause\":\"not_run\""), "{run}");
    assert!(!run.contains("\"status\":\"no_verdict\""), "{run}");
    assert!(run.contains("0/0"), "{run}");
    let again = reemit_verdict_log(&stream).unwrap();
    assert_eq!(again, stream);
    println!("[v5] empty ledger not_run: 1/1");
}

#[test]
fn v6_seed_verdict_tokens_appear_in_the_stream() {
    let stream = seed_ledger().verdict_log_stream(Some(&seed_ledger().anchor()));
    for token in [
        "ACCEPT",
        "REFUSE-BUDGET",
        "REFUSE-RUNG",
        "INCONCLUSIVE",
        "COULD-NOT-LOOK",
    ] {
        assert!(stream.contains(token), "missing {token}");
    }
    // A recorded refusal is not a chain reject.
    assert!(!stream.contains("\"status\":\"reject\""));
    println!("[v6] verdict tokens present: 5/5");
}

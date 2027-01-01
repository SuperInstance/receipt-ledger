//! Signature plants from PRE-REGISTRATION-0.2.3.md. Feature `sig` required.

mod common;

use common::seed_ledger;
use receipt_ledger::{
    public_key, sign_verdict_log_stream, verify_verdict_log_stream, STREAM_PAYLOAD_TYPE,
};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn sk1() -> [u8; 32] {
    let v = unhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let mut a = [0u8; 32];
    a.copy_from_slice(&v);
    a
}

fn sk2() -> [u8; 32] {
    let v = unhex("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb");
    let mut a = [0u8; 32];
    a.copy_from_slice(&v);
    a
}

fn flip_sig_byte(sidecar: &str) -> String {
    let marker = "\"sig\":\"";
    let start = sidecar.find(marker).expect("sig field") + marker.len();
    let mut bytes = sidecar.as_bytes().to_vec();
    bytes[start] = if bytes[start] == b'A' { b'B' } else { b'A' };
    String::from_utf8(bytes).unwrap()
}

#[test]
fn good_signature_verifies_and_default_stream_is_unsigned() {
    let ledger = seed_ledger();
    let anchor = ledger.anchor();
    let stream = ledger.verdict_log_stream(Some(&anchor));
    assert!(!stream.contains("payloadType"), "{stream}");
    assert!(!stream.contains("\"signatures\""), "{stream}");
    let sidecar = sign_verdict_log_stream(&stream, &sk1()).expect("sign");
    assert!(sidecar.contains(STREAM_PAYLOAD_TYPE), "{sidecar}");
    let pk = public_key(&sk1());
    verify_verdict_log_stream(&stream, &sidecar, &pk).expect("good signature");
    let again = sign_verdict_log_stream(&stream, &sk1()).expect("sign again");
    assert_eq!(again, sidecar);
    println!("[sig] good signature verified: 1/1");
    println!("[sig] default stream unsigned: 1/1");
    println!("[sig] two signs identical: 1/1");
}

#[test]
fn forged_signature_is_refused() {
    let stream = seed_ledger().verdict_log_stream(None);
    let sidecar = sign_verdict_log_stream(&stream, &sk1()).expect("sign");
    let forged = flip_sig_byte(&sidecar);
    let pk = public_key(&sk1());
    let refused = verify_verdict_log_stream(&stream, &forged, &pk).is_err();
    assert!(refused, "forged signature must be refused");
    println!("[sig] forged signature refused: 1/1");
}

#[test]
fn wrong_key_is_refused() {
    let stream = seed_ledger().verdict_log_stream(None);
    let sidecar = sign_verdict_log_stream(&stream, &sk1()).expect("sign");
    let wrong = public_key(&sk2());
    let refused = verify_verdict_log_stream(&stream, &sidecar, &wrong).is_err();
    assert!(refused, "wrong key must be refused");
    println!("[sig] wrong-key signature refused: 1/1");
}

#[test]
fn tampered_stream_under_valid_signature_is_refused() {
    let ledger = seed_ledger();
    let stream = ledger.verdict_log_stream(Some(&ledger.anchor()));
    let sidecar = sign_verdict_log_stream(&stream, &sk1()).expect("sign");
    let pk = public_key(&sk1());
    verify_verdict_log_stream(&stream, &sidecar, &pk).expect("original verifies");
    let mut tampered = stream.clone();
    tampered.push(' ');
    let refused = verify_verdict_log_stream(&tampered, &sidecar, &pk).is_err();
    assert!(refused, "tampered stream must be refused");
    println!("[sig] tampered stream under valid signature refused: 1/1");
}

#[test]
fn empty_stream_can_be_signed_and_verified() {
    let stream = receipt_ledger::Ledger::new().verdict_log_stream(None);
    assert_eq!(stream.lines().count(), 1);
    assert!(stream.contains("\"status\":\"not_run\""), "{stream}");
    let sidecar = sign_verdict_log_stream(&stream, &sk1()).expect("sign empty");
    verify_verdict_log_stream(&stream, &sidecar, &public_key(&sk1())).expect("empty verifies");
    println!("[sig] empty stream signed and verified: 1/1");
}

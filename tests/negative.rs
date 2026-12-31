//! Negative controls: forged receipts and rewritten logs must fail verify.

mod common;

use common::{seed_events, seed_ledger, ts};
use honest_core::FaultKind;
use receipt_ledger::{
    payload_sha256, replay, Outcome, Receipt, Verdict, VerifyFault, DEFAULT_GENESIS,
};

/// A forged receipt: a refusal rewritten as an acceptance, chain head left
/// alone. Verify must fail at the exact record.
#[test]
fn forged_receipt_fails_verify() {
    let mut ledger = seed_ledger();
    let anchor = ledger.anchor();
    ledger.get_mut(3).unwrap().receipt.verdict = Verdict::Accept;
    match ledger.verify(Some(&anchor)) {
        Err(VerifyFault::Record { index, kind }) => {
            assert_eq!(index, 3);
            assert_eq!(kind, FaultKind::StoredHead);
        }
        other => panic!("forgery not caught at the exact index: {:?}", other),
    }
}

/// A consistent rewrite: an attacker forges several verdicts and rebuilds
/// the whole chain, recomputing every head. Only the out-of-band anchor
/// catches it — and it must say so.
#[test]
fn consistent_rewrite_is_caught_only_by_the_anchor() {
    let ledger = seed_ledger();
    let anchor = ledger.anchor();
    let mut events = seed_events();
    events[0].verdict = Verdict::Accept;
    events[1].verdict = Verdict::Accept;
    events[3].verdict = Verdict::Accept;
    let forged = replay(DEFAULT_GENESIS, &events);
    // With the anchor: the rewritten chain fails at the end.
    assert!(matches!(
        forged.verify(Some(&anchor)),
        Err(VerifyFault::End {
            kind: FaultKind::FinalHead
        })
    ));
    // Without it: internal consistency only, reported honestly.
    assert!(matches!(
        forged.verify(None),
        Ok(Outcome::Unanchored { records: 6 })
    ));
}

/// Truncation and extension fail at the end, never silently.
#[test]
fn truncation_and_extension_fail_at_the_end() {
    let ledger = seed_ledger();
    let anchor = ledger.anchor();
    let truncated = replay(DEFAULT_GENESIS, &seed_events()[..5]);
    assert!(matches!(
        truncated.verify(Some(&anchor)),
        Err(VerifyFault::End {
            kind: FaultKind::Count
        })
    ));
    let mut events = seed_events();
    events.push(Receipt::new(
        "intruder",
        "append",
        payload_sha256(b"unauthorised"),
        Verdict::Accept,
        ts(6),
        None,
    ));
    let extended = replay(DEFAULT_GENESIS, &events);
    assert!(matches!(
        extended.verify(Some(&anchor)),
        Err(VerifyFault::End {
            kind: FaultKind::Count
        })
    ));
}

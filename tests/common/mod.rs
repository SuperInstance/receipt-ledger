#![allow(dead_code)]
//! Shared seed fixtures for the integration tests.

use receipt_ledger::{
    payload_sha256, Cert, Hlc, Ledger, Receipt, Refusal, Value, Verdict, WhereMeasured,
};

/// Fixed physical time for the seed run: 1700000000000 ms.
pub fn ts(logical: u16) -> u64 {
    Hlc::new(1_700_000_000_000, logical).unwrap().0
}

/// The fixed seed event sequence: six events covering all four verdict
/// shapes and all four locus shapes.
pub fn seed_events() -> Vec<Receipt> {
    vec![
        Receipt::new(
            "scout",
            "read-sensor",
            payload_sha256(b"sensor-frame-0"),
            Verdict::Accept,
            ts(0),
            Some(WhereMeasured::channel_only(2)),
        ),
        Receipt::new(
            "scout",
            "store-cache",
            payload_sha256(b"cache-blob-1"),
            Verdict::refuse_with(
                Refusal::Budget,
                Cert::new("budget", "headroom", Value::int(512)),
            ),
            ts(1),
            None,
        ),
        Receipt::new(
            "planner",
            "decide-route",
            payload_sha256(b"route-plan-2"),
            Verdict::Accept,
            ts(2),
            Some(WhereMeasured::at(1, 9)),
        ),
        Receipt::new(
            "planner",
            "announce",
            payload_sha256(b"announcement-3"),
            Verdict::refuse(Refusal::Rung),
            ts(3),
            None,
        ),
        Receipt::new(
            "auditor",
            "audit-summary",
            payload_sha256(b"audit-draft-4"),
            Verdict::Inconclusive,
            ts(4),
            Some(WhereMeasured::whole()),
        ),
        Receipt::new(
            "auditor",
            "report",
            payload_sha256(b"report-5"),
            Verdict::CouldNotLook,
            ts(5),
            None,
        ),
    ]
}

/// The seed ledger: the seed events over the default genesis.
pub fn seed_ledger() -> Ledger {
    let mut ledger = Ledger::new();
    for event in seed_events() {
        ledger.push(event).unwrap();
    }
    ledger
}

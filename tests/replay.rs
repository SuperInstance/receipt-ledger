//! Replay determinism: two replays of the same events must be byte-identical
//! (the pre-registered kill criterion is checked here).

mod common;

use common::{seed_events, seed_ledger};
use receipt_ledger::{replay, replay_checked, Outcome, ReplayError, DEFAULT_GENESIS};

#[test]
fn two_replays_are_byte_identical() {
    let ledger = seed_ledger();
    let events = seed_events();
    let r1 = replay(DEFAULT_GENESIS, &events);
    let r2 = replay(DEFAULT_GENESIS, &events);
    assert_eq!(r1.root(), r2.root());
    assert_eq!(r1.to_bytes(), r2.to_bytes());
    assert_eq!(r1.to_text(), r2.to_text());
    let anchor = ledger.anchor();
    assert_eq!(
        r1.verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 6 })
    );
}

#[test]
fn replay_checked_accepts_the_original_events() {
    let ledger = seed_ledger();
    replay_checked(&ledger, &seed_events()).unwrap();
}

#[test]
fn divergence_is_detected() {
    let ledger = seed_ledger();
    let mut events = seed_events();
    events[4].timestamp_logical += 1;
    match replay_checked(&ledger, &events) {
        Err(ReplayError::RootMismatch { .. }) => {}
        other => panic!("expected RootMismatch, got {:?}", other),
    }
    let short = &seed_events()[..5];
    assert!(matches!(
        replay_checked(&ledger, short),
        Err(ReplayError::RootMismatch { .. })
    ));
}

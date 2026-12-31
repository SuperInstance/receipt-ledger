//! Replay: re-derive a ledger from an event sequence and check reproducibility.

use honest_core::Digest;

use crate::ledger::Ledger;
use crate::receipt::Receipt;

/// Re-derive a ledger from a genesis declaration and an event sequence.
///
/// The rebuilt ledger is byte-for-byte the original when the events are the
/// original events; [`replay_checked`] asserts that.
pub fn replay(genesis: &[u8], events: &[Receipt]) -> Ledger {
    let mut ledger = Ledger::with_genesis(genesis);
    for event in events {
        // Events come from a ledger that already validated them.
        ledger
            .push(*event)
            .expect("replayed event was valid at original push");
    }
    ledger
}

/// Why a replay diverged from the original ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// The rebuilt chain head differs from the original root.
    RootMismatch {
        /// The original root.
        expected: Digest,
        /// The rebuilt root.
        got: Digest,
    },
    /// Roots matched but an exported byte differed. Should be unreachable;
    /// reported rather than trusted.
    EncodingMismatch,
}

impl core::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::RootMismatch { expected, got } => write!(
                f,
                "replay root {} differs from the original {}",
                crate::render::digest_hex(got),
                crate::render::digest_hex(expected)
            ),
            Self::EncodingMismatch => f.write_str("replay exported bytes differ"),
        }
    }
}

impl std::error::Error for ReplayError {}

/// Re-derive the ledger from `events` and assert reproducibility: same root
/// and same exported bytes. Two divergent replays mean the ledger is not
/// sound; this function is how that is caught, not assumed.
pub fn replay_checked(original: &Ledger, events: &[Receipt]) -> Result<(), ReplayError> {
    let rebuilt = replay(original.genesis(), events);
    if rebuilt.root() != original.root() {
        return Err(ReplayError::RootMismatch {
            expected: original.root(),
            got: rebuilt.root(),
        });
    }
    if rebuilt.to_bytes() != original.to_bytes() {
        return Err(ReplayError::EncodingMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{payload_sha256, Hlc, Verdict};

    fn event(n: u16) -> Receipt {
        Receipt::new(
            "scout",
            "read-sensor",
            payload_sha256(b"frame"),
            Verdict::Accept,
            Hlc::new(1_700_000_000_000, n).unwrap().0,
            None,
        )
    }

    #[test]
    fn replay_of_the_same_events_is_byte_identical() {
        let events = [event(0), event(1)];
        let mut original = crate::Ledger::new();
        original.push(event(0)).unwrap();
        original.push(event(1)).unwrap();
        replay_checked(&original, &events).unwrap();
        let r1 = replay(crate::DEFAULT_GENESIS, &events);
        let r2 = replay(crate::DEFAULT_GENESIS, &events);
        assert_eq!(r1.root(), r2.root());
        assert_eq!(r1.to_bytes(), r2.to_bytes());
    }

    #[test]
    fn a_changed_event_diverges() {
        let mut original = crate::Ledger::new();
        original.push(event(0)).unwrap();
        let mut changed = event(0);
        changed.timestamp_logical += 1;
        assert!(matches!(
            replay_checked(&original, &[changed]),
            Err(ReplayError::RootMismatch { .. })
        ));
    }
}

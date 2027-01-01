//! The ledger: an append-only, hash-chained sequence of receipts.

use honest_core::{Anchor, Chain, Digest, FaultKind, Outcome, Verifier};

use crate::receipt::Receipt;

/// One stored receipt plus the chain head its canonical bytes produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The receipt as stored.
    pub receipt: Receipt,
    /// The chain head after this receipt's row was appended.
    pub head: Digest,
}

/// Why [`Ledger::push`] refused a receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushError {
    /// The actor label was empty.
    EmptyActor,
    /// The action-kind label was empty.
    EmptyActionKind,
}

impl core::fmt::Display for PushError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyActor => f.write_str("actor label is empty"),
            Self::EmptyActionKind => f.write_str("action-kind label is empty"),
        }
    }
}

impl std::error::Error for PushError {}

/// Where verification failed, with the exact record it failed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyFault {
    /// The genesis bytes do not hash to the anchored digest (seq 0).
    Genesis,
    /// The record at this exact 0-based index failed.
    Record {
        /// Exact index of the offending record.
        index: usize,
        /// What failed.
        kind: FaultKind,
    },
    /// The end of the log failed against the anchor.
    End {
        /// What failed.
        kind: FaultKind,
    },
}

impl core::fmt::Display for VerifyFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Genesis => f.write_str("genesis digest does not match the anchor (seq 0)"),
            Self::Record { index, kind } => {
                write!(f, "record {} is bad: {:?}", index, kind)
            }
            Self::End { kind } => write!(f, "end of log does not match the anchor: {:?}", kind),
        }
    }
}

impl std::error::Error for VerifyFault {}

/// Why [`Ledger::push_with_order`] refused a receipt.
///
/// [`PushError`] stays the two-variant 0.1.0 enum. The HLC refusal is a
/// separate type so exhaustive matches on [`PushError`] keep compiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderedPushError {
    /// The receipt failed the ordinary push checks.
    Push(PushError),
    /// The HLC order check is on and this timestamp is strictly less than
    /// the previous receipt's.
    HlcOrder {
        /// Previous receipt's logical timestamp.
        previous: u64,
        /// This receipt's logical timestamp.
        got: u64,
    },
}

impl core::fmt::Display for OrderedPushError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Push(e) => write!(f, "{e}"),
            Self::HlcOrder { previous, got } => write!(
                f,
                "logical timestamp {got} is earlier than the previous {previous}"
            ),
        }
    }
}

impl std::error::Error for OrderedPushError {}

/// An append-only, hash-chained ledger of receipts.
///
/// The chain is `honest_core`'s domain-separated SHA-256 chain (`DOMAIN`);
/// this crate stores the receipts and their per-record heads, and delegates
/// every recomputation to [`honest_core::Verifier`].
#[derive(Clone, Debug)]
pub struct Ledger {
    genesis: Vec<u8>,
    chain: Chain<'static>,
    entries: Vec<Entry>,
    hlc_order_check: bool,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

impl Ledger {
    /// A new ledger over [`crate::DEFAULT_GENESIS`].
    pub fn new() -> Self {
        Self::with_genesis(crate::DEFAULT_GENESIS)
    }

    /// A new ledger over caller-declared genesis bytes.
    pub fn with_genesis(genesis: &[u8]) -> Self {
        Self {
            genesis: genesis.to_vec(),
            chain: Chain::new(crate::DOMAIN, genesis),
            entries: Vec::new(),
            hlc_order_check: false,
        }
    }

    /// Whether the optional HLC order check is on. OFF by default.
    pub fn hlc_order_check(&self) -> bool {
        self.hlc_order_check
    }

    /// Turn the optional HLC order check on or off.
    ///
    /// OFF by default, so [`Ledger::push`] keeps its 0.1.0 behaviour. The
    /// check is applied by [`Ledger::push_with_order`], not by
    /// [`Ledger::push`]: `push` keeps the 0.1.0 signature and the 0.1.0
    /// [`PushError`] set.
    pub fn set_hlc_order_check(&mut self, on: bool) {
        self.hlc_order_check = on;
    }

    /// The declared genesis bytes.
    pub fn genesis(&self) -> &[u8] {
        &self.genesis
    }

    /// Records in the ledger.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the ledger is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The chain head: the ledger's root digest.
    pub fn root(&self) -> Digest {
        self.chain.head()
    }

    /// The anchor a third party needs to verify everything written so far.
    pub fn anchor(&self) -> Anchor {
        self.chain.anchor()
    }

    /// Append a receipt; returns the new chain head.
    ///
    /// The receipt's own [`Receipt::seq`] is ignored: the ledger assigns
    /// positions, so a caller cannot smuggle one.
    pub fn push(&mut self, mut receipt: Receipt) -> Result<Digest, PushError> {
        if receipt.actor.is_empty() {
            return Err(PushError::EmptyActor);
        }
        if receipt.action_kind.is_empty() {
            return Err(PushError::EmptyActionKind);
        }
        receipt.seq = self.entries.len() as u64;
        let head = self.chain.append(&receipt);
        self.entries.push(Entry { receipt, head });
        Ok(head)
    }

    /// Append a receipt, applying the optional HLC order check.
    ///
    /// When [`Ledger::hlc_order_check`] is OFF (the default), this is
    /// [`Ledger::push`]. When it is ON, a receipt whose
    /// [`crate::Receipt::timestamp_logical`] is strictly less than the
    /// previous receipt's is refused and the ledger is left unchanged.
    /// Equal timestamps are accepted.
    pub fn push_with_order(&mut self, receipt: Receipt) -> Result<Digest, OrderedPushError> {
        if self.hlc_order_check {
            if let Some(prev) = self.entries.last() {
                if receipt.timestamp_logical < prev.receipt.timestamp_logical {
                    return Err(OrderedPushError::HlcOrder {
                        previous: prev.receipt.timestamp_logical,
                        got: receipt.timestamp_logical,
                    });
                }
            }
        }
        self.push(receipt).map_err(OrderedPushError::Push)
    }

    /// Store a decoded entry whose head has already been checked.
    pub(crate) fn restore_entry(&mut self, entry: Entry) {
        let head = self.chain.append(&entry.receipt);
        debug_assert_eq!(head, entry.head);
        self.entries.push(Entry {
            receipt: entry.receipt,
            head,
        });
    }

    /// The entry at position `i`, if any.
    pub fn get(&self, i: usize) -> Option<&Entry> {
        self.entries.get(i)
    }

    /// Mutable entry at position `i`, if any. Mutating a stored entry breaks
    /// the chain by design; [`Ledger::verify`] then fails at that exact
    /// index.
    pub fn get_mut(&mut self, i: usize) -> Option<&mut Entry> {
        self.entries.get_mut(i)
    }

    /// Iterate over entries in append order.
    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    /// Verify the whole ledger and name the first bad record.
    ///
    /// With `anchor` (read out of band), the genesis digest, the record count
    /// and the final head must match; without it, only internal consistency
    /// is checked and the result is reported as [`Outcome::Unanchored`],
    /// never as a plain OK.
    pub fn verify(&self, anchor: Option<&Anchor>) -> Result<Outcome, VerifyFault> {
        let mut v = Verifier::new(crate::DOMAIN, &self.genesis, anchor)
            .map_err(|_| VerifyFault::Genesis)?;
        for entry in &self.entries {
            v.push(&entry.receipt, Some(&entry.head), true)
                .map_err(|f| {
                    // Seq 0 is the genesis; record n is seq n + 1 (the verifier
                    // counts the genesis as 0).
                    match f.seq {
                        0 => VerifyFault::Genesis,
                        seq => VerifyFault::Record {
                            index: (seq - 1) as usize,
                            kind: f.kind,
                        },
                    }
                })?;
        }
        v.finish().map_err(|f| VerifyFault::End { kind: f.kind })
    }

    /// The canonical export image: magic, version, count, head, then one
    /// `row_len ‖ row bytes ‖ head` per entry. For comparison and pinning;
    /// genesis bytes and any anchor stay out of band.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + 1 + 8 + 32 + self.entries.len() * 160);
        out.extend_from_slice(&crate::MAGIC);
        out.push(crate::VERSION);
        out.extend_from_slice(&(self.entries.len() as u64).to_le_bytes());
        out.extend_from_slice(&self.root());
        for entry in &self.entries {
            let row = entry.receipt.encode_vec();
            out.extend_from_slice(&(row.len() as u64).to_le_bytes());
            out.extend_from_slice(&row);
            out.extend_from_slice(&entry.head);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{payload_sha256, Hlc, Verdict};
    use honest_core::genesis_head;

    fn receipt() -> Receipt {
        Receipt::new(
            "scout",
            "read-sensor",
            payload_sha256(b"frame"),
            Verdict::Accept,
            Hlc::new(1_700_000_000_000, 0).unwrap().0,
            None,
        )
    }

    #[test]
    fn empty_ledger_root_is_the_genesis_head() {
        let l = crate::Ledger::new();
        assert_eq!(
            l.root(),
            genesis_head(crate::DOMAIN, crate::DEFAULT_GENESIS)
        );
        assert!(l.is_empty());
    }

    #[test]
    fn push_assigns_seq_and_heads() {
        let mut l = crate::Ledger::new();
        l.push(receipt()).unwrap();
        l.push(receipt()).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l.get(0).unwrap().receipt.seq, 0);
        assert_eq!(l.get(1).unwrap().receipt.seq, 1);
        assert_ne!(l.get(0).unwrap().head, l.get(1).unwrap().head);
    }

    #[test]
    fn empty_labels_are_refused() {
        let mut l = crate::Ledger::new();
        let mut r = receipt();
        r.actor = "";
        assert_eq!(l.push(r), Err(PushError::EmptyActor));
        let mut r = receipt();
        r.action_kind = "";
        assert_eq!(l.push(r), Err(PushError::EmptyActionKind));
        assert!(l.is_empty());
    }

    #[test]
    fn empty_ledger_verifies_against_its_own_anchor() {
        let l = crate::Ledger::new();
        let a = l.anchor();
        assert_eq!(l.verify(Some(&a)), Ok(Outcome::Anchored { records: 0 }));
    }
}

//! The receipt: one agent action event, canonically encoded.

use honest_core::{Digest, Refusal, Row, Sha256, Sink, Verdict, WhereMeasured};

/// One agent action event.
///
/// Canonical encoding (version tag `RCPT1`, length-prefixed UTF-8,
/// little-endian integers, no floats — the family's certificate-row
/// conventions):
///
/// ```text
/// "RCPT1"
/// seq                u64 LE   (assigned by Ledger::push; 0-based position)
/// actor              u32 len ‖ UTF-8 bytes (non-empty)
/// action_kind        u32 len ‖ UTF-8 bytes (non-empty)
/// payload_digest     32 bytes
/// verdict            u8 tag: 0 accept | 1 refuse | 2 inconclusive | 3 could-not-look
///                      refuse: refusal u8 (index into honest_core::Refusal::ALL)
///                        cert 0x00 | 0x01 ‖ kind u32 len ‖ bytes ‖ unit u32 len ‖ bytes
///                                          ‖ rule 0x00 | 0x01 ‖ u32 len ‖ bytes
///                                          ‖ num i64 LE ‖ den u64 LE
/// timestamp_logical  u64 LE   (weight-journal Hlc word)
/// locus              0x00 | 0x01 ‖ channel 0x00 | 0x01 ‖ u32 LE ‖ frame 0x00 | 0x01 ‖ u64 LE
/// ```
///
/// [`Receipt::new`] leaves [`Receipt::seq`] at 0; [`crate::Ledger::push`]
/// assigns it, so a caller cannot smuggle a position into the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Receipt {
    /// Position in the ledger (0-based), assigned by `Ledger::push`.
    pub seq: u64,
    /// Who acted (a stable label; non-empty).
    pub actor: &'static str,
    /// What kind of action it was (a stable label; non-empty).
    pub action_kind: &'static str,
    /// SHA-256 of the action's payload bytes.
    pub payload_digest: Digest,
    /// The decision that came with the action.
    pub verdict: Verdict,
    /// Logical timestamp: a weight-journal `Hlc` word (48-bit physical
    /// milliseconds in the high bits, 16-bit logical counter in the low
    /// bits; join semantics is `max`).
    pub timestamp_logical: u64,
    /// Where the action was measured, when known.
    pub locus: Option<WhereMeasured>,
}

impl Receipt {
    /// A receipt with [`Receipt::seq`] unset (the ledger assigns it on push).
    pub const fn new(
        actor: &'static str,
        action_kind: &'static str,
        payload_digest: Digest,
        verdict: Verdict,
        timestamp_logical: u64,
        locus: Option<WhereMeasured>,
    ) -> Self {
        Self {
            seq: 0,
            actor,
            action_kind,
            payload_digest,
            verdict,
            timestamp_logical,
            locus,
        }
    }

    /// A receipt whose actor and action kind are built at runtime.
    ///
    /// The labels are interned into the published `&'static str` fields.
    /// [`Receipt::new`] remains the constructor for labels that are already
    /// `'static`. Empty labels are accepted here and refused by
    /// [`crate::Ledger::push`], the same rule [`Receipt::new`] follows.
    pub fn from_owned(
        actor: &str,
        action_kind: &str,
        payload_digest: Digest,
        verdict: Verdict,
        timestamp_logical: u64,
        locus: Option<WhereMeasured>,
    ) -> Self {
        Self::new(
            crate::intern::intern_label(actor),
            crate::intern::intern_label(action_kind),
            payload_digest,
            verdict,
            timestamp_logical,
            locus,
        )
    }

    /// The receipt's canonical row bytes.
    pub fn encode_vec(&self) -> Vec<u8> {
        let mut sink = VecSink(Vec::new());
        self.encode(&mut sink);
        sink.0
    }
}

impl Row for Receipt {
    fn encode<S: Sink>(&self, out: &mut S) {
        out.put(b"RCPT1");
        out.put(&self.seq.to_le_bytes());
        put_str(out, self.actor);
        put_str(out, self.action_kind);
        out.put(&self.payload_digest);
        encode_verdict(out, self.verdict);
        out.put(&self.timestamp_logical.to_le_bytes());
        match self.locus {
            None => out.put(&[0]),
            Some(w) => {
                out.put(&[1]);
                put_opt_u32(out, w.channel);
                put_opt_u64(out, w.frame);
            }
        }
    }
}

/// SHA-256 of a payload: the digest a receipt carries for it.
pub fn payload_sha256(bytes: &[u8]) -> Digest {
    Sha256::digest_parts(&[bytes])
}

fn encode_verdict<S: Sink>(out: &mut S, v: Verdict) {
    match v {
        Verdict::Accept => out.put(&[0]),
        Verdict::Refuse { why, cert } => {
            out.put(&[1]);
            let idx = Refusal::ALL
                .iter()
                .position(|r| *r == why)
                .expect("refusal kind is in Refusal::ALL");
            out.put(&[idx as u8]);
            match cert {
                None => out.put(&[0]),
                Some(c) => {
                    out.put(&[1]);
                    put_str(out, c.kind);
                    put_str(out, c.unit);
                    put_opt_str(out, c.rule);
                    out.put(&c.bound.num().to_le_bytes());
                    out.put(&c.bound.den().to_le_bytes());
                }
            }
        }
        Verdict::Inconclusive => out.put(&[2]),
        Verdict::CouldNotLook => out.put(&[3]),
    }
}

fn put_str<S: Sink>(out: &mut S, s: &str) {
    out.put(&(s.len() as u32).to_le_bytes());
    out.put(s.as_bytes());
}

fn put_opt_str<S: Sink>(out: &mut S, s: Option<&str>) {
    match s {
        None => out.put(&[0]),
        Some(s) => {
            out.put(&[1]);
            put_str(out, s);
        }
    }
}

fn put_opt_u32<S: Sink>(out: &mut S, v: Option<u32>) {
    match v {
        None => out.put(&[0]),
        Some(v) => {
            out.put(&[1]);
            out.put(&v.to_le_bytes());
        }
    }
}

fn put_opt_u64<S: Sink>(out: &mut S, v: Option<u64>) {
    match v {
        None => out.put(&[0]),
        Some(v) => {
            out.put(&[1]);
            out.put(&v.to_le_bytes());
        }
    }
}

/// A [`Sink`] that collects into a `Vec`.
struct VecSink(Vec<u8>);

impl Sink for VecSink {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honest_core::Cert;

    fn receipt(verdict: Verdict, locus: Option<WhereMeasured>) -> Receipt {
        Receipt::new("a", "b", [0u8; 32], verdict, 7, locus)
    }

    #[test]
    fn encoding_starts_with_tag_and_is_deterministic() {
        let r = receipt(Verdict::Accept, None);
        assert_eq!(r.encode_vec(), r.encode_vec());
        assert_eq!(&r.encode_vec()[..5], b"RCPT1");
    }

    #[test]
    fn verdict_tags_differ() {
        let tags: Vec<u8> = [
            receipt(Verdict::Accept, None),
            receipt(Verdict::refuse(Refusal::Stale), None),
            receipt(Verdict::Inconclusive, None),
            receipt(Verdict::CouldNotLook, None),
        ]
        .iter()
        .map(|r| {
            let bytes = r.encode_vec();
            // tag (5) + seq (8) + actor (4+1) + action (4+1) + payload (32)
            bytes[55]
        })
        .collect();
        assert_eq!(tags, vec![0, 1, 2, 3]);
    }

    #[test]
    fn refusal_tags_cover_the_closed_vocabulary() {
        for (idx, refusal) in Refusal::ALL.iter().enumerate() {
            let r = receipt(Verdict::refuse(*refusal), None);
            let bytes = r.encode_vec();
            assert_eq!(bytes[55], 1);
            assert_eq!(bytes[56], idx as u8);
        }
    }

    #[test]
    fn cert_and_locus_options_change_the_encoding() {
        let plain = receipt(Verdict::refuse(Refusal::Budget), None);
        let with_cert = receipt(
            Verdict::refuse_with(
                Refusal::Budget,
                Cert::new("budget", "headroom", honest_core::Value::int(1)),
            ),
            None,
        );
        assert_ne!(plain.encode_vec(), with_cert.encode_vec());
        let no_locus = receipt(Verdict::Accept, None);
        let with_locus = receipt(Verdict::Accept, Some(WhereMeasured::whole()));
        assert_ne!(no_locus.encode_vec(), with_locus.encode_vec());
    }

    #[test]
    fn payload_digest_is_sha256_of_the_bytes() {
        assert_eq!(payload_sha256(b"abc"), Sha256::digest_parts(&[b"abc"]));
    }
}

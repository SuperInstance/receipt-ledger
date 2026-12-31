//! Human-readable rendering: one plain-language audit line per receipt.

use honest_core::{sha256::hex, Verdict, WhereMeasured};
use weight_journal::record::Hlc;

use crate::ledger::{Entry, Ledger};

/// Lower-case hex of a digest, as a `String`.
pub fn digest_hex(d: &honest_core::Digest) -> String {
    let bytes = hex(d);
    // hex() only ever writes ASCII.
    String::from_utf8(bytes.to_vec()).expect("hex bytes are ASCII")
}

impl Ledger {
    /// The full human-readable audit trail: a header line, one plain-language
    /// line per receipt, and a root footer.
    ///
    /// Each record line reads "who did what, with which verdict, at which
    /// logical time, with which payload and chain digests" — the artifact an
    /// opaque log cannot give a non-specialist.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        out.push_str("receipt-ledger audit trail\n");
        out.push_str(&format!(
            "genesis: sha256 {}\n",
            digest_hex(&self.anchor().genesis_sha256)
        ));
        for (i, entry) in self.iter().enumerate() {
            out.push_str(&entry_line(i, entry));
            out.push('\n');
        }
        let n = self.len();
        out.push_str(&format!(
            "root {} ({} {})\n",
            digest_hex(&self.root()),
            n,
            if n == 1 { "record" } else { "records" },
        ));
        out
    }
}

fn entry_line(index: usize, entry: &Entry) -> String {
    let ts = Hlc(entry.receipt.timestamp_logical);
    let mut line = format!(
        "#{index} {} did {}: {}; at logical-time {}:{}; payload digest {}; chain head {}",
        entry.receipt.actor,
        entry.receipt.action_kind,
        verdict_phrase(&entry.receipt.verdict),
        ts.physical_ms(),
        ts.logical(),
        digest_hex(&entry.receipt.payload_digest),
        digest_hex(&entry.head),
    );
    if let Some(w) = entry.receipt.locus {
        line.push_str(&format!("; locus {}", locus_phrase(&w)));
    }
    line
}

fn verdict_phrase(v: &Verdict) -> String {
    match v {
        Verdict::Accept => "accepted".to_string(),
        Verdict::Refuse { why, cert } => match cert {
            None => format!("refused ({})", why.code()),
            Some(c) => {
                let rule = match c.rule {
                    None => String::new(),
                    Some(r) => format!(" rule {}", r),
                };
                format!(
                    "refused ({}; cert {}/{} {}/{}{})",
                    why.code(),
                    c.kind,
                    c.unit,
                    c.bound.num(),
                    c.bound.den(),
                    rule
                )
            }
        },
        Verdict::Inconclusive => "inconclusive".to_string(),
        Verdict::CouldNotLook => "could not look".to_string(),
    }
}

fn locus_phrase(w: &WhereMeasured) -> String {
    match (w.channel, w.frame) {
        (Some(c), Some(f)) => format!("channel={} frame={}", c, f),
        (Some(c), None) => format!("channel={}", c),
        (None, Some(f)) => format!("frame={}", f),
        (None, None) => "whole".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honest_core::{Cert, Refusal, Value};

    #[test]
    fn verdict_phrases_cover_every_shape() {
        assert_eq!(verdict_phrase(&Verdict::Accept), "accepted");
        assert_eq!(
            verdict_phrase(&Verdict::refuse(Refusal::Budget)),
            "refused (REFUSE-BUDGET)"
        );
        assert_eq!(
            verdict_phrase(&Verdict::refuse_with(
                Refusal::Budget,
                Cert::new("budget", "headroom", Value::int(512))
            )),
            "refused (REFUSE-BUDGET; cert budget/headroom 512/1)"
        );
        assert_eq!(verdict_phrase(&Verdict::Inconclusive), "inconclusive");
        assert_eq!(verdict_phrase(&Verdict::CouldNotLook), "could not look");
    }

    #[test]
    fn locus_phrases_cover_every_shape() {
        assert_eq!(locus_phrase(&WhereMeasured::at(1, 9)), "channel=1 frame=9");
        assert_eq!(locus_phrase(&WhereMeasured::channel_only(2)), "channel=2");
        assert_eq!(locus_phrase(&WhereMeasured::frame_only(7)), "frame=7");
        assert_eq!(locus_phrase(&WhereMeasured::whole()), "whole");
    }
}

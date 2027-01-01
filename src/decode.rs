//! Strict decode of a [`crate::Ledger::to_bytes`] image.
//!
//! The image layout is the 0.1.0 layout, unchanged:
//!
//! ```text
//! magic     4 bytes  b"RLDG"
//! version   u8       1
//! count     u64 LE
//! root      32 bytes
//! record    row_len u64 LE ‖ row bytes ‖ head 32 bytes
//! ```
//!
//! Decode refuses bad magic, bad version, truncation, trailing bytes, a
//! row that is not a canonical receipt, a stored head that does not match
//! the recomputed head, and a header root that does not match the
//! recomputed root. A record fault names the exact 0-based index.

use honest_core::{next_head, Cert, Digest, Refusal, Value, Verdict, WhereMeasured};

use crate::intern::intern_label;
use crate::ledger::{Entry, Ledger};
use crate::receipt::Receipt;

/// Why [`Ledger::from_bytes`] refused an image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Input shorter than the fixed header.
    ShortHeader,
    /// Magic is not [`crate::MAGIC`].
    BadMagic,
    /// Version is not [`crate::VERSION`].
    BadVersion,
    /// Input ended before the next field. `index` is the record being
    /// read, when the header had already been accepted.
    Truncated {
        /// Record index, if a record was being read.
        index: Option<usize>,
    },
    /// Bytes remain after the declared record count.
    TrailingBytes,
    /// The row at this exact index is not a canonical receipt.
    InvalidRecord {
        /// Exact 0-based index of the offending record.
        index: usize,
    },
    /// The stored head at this exact index does not match the recomputed
    /// head.
    BrokenChain {
        /// Exact 0-based index of the offending record.
        index: usize,
    },
    /// Every record recomputed, but the header root is not the final head.
    RootMismatch,
}

impl DecodeError {
    /// The record index this fault names, when the fault is tied to a
    /// record.
    pub fn record_index(self) -> Option<usize> {
        match self {
            Self::Truncated { index } => index,
            Self::InvalidRecord { index } | Self::BrokenChain { index } => Some(index),
            Self::ShortHeader
            | Self::BadMagic
            | Self::BadVersion
            | Self::TrailingBytes
            | Self::RootMismatch => None,
        }
    }
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ShortHeader => f.write_str("ledger image is shorter than the header"),
            Self::BadMagic => f.write_str("ledger image magic is not RLDG"),
            Self::BadVersion => f.write_str("ledger image version is not 1"),
            Self::Truncated { index: None } => f.write_str("ledger image is truncated"),
            Self::Truncated { index: Some(i) } => {
                write!(f, "ledger image is truncated at record {i}")
            }
            Self::TrailingBytes => f.write_str("ledger image has trailing bytes"),
            Self::InvalidRecord { index } => {
                write!(f, "record {index} is not a canonical receipt")
            }
            Self::BrokenChain { index } => {
                write!(f, "record {index} stored head does not match the chain")
            }
            Self::RootMismatch => {
                f.write_str("ledger image root does not match the recomputed head")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

const HEADER_LEN: usize = 4 + 1 + 8 + 32;

impl Ledger {
    /// Strict decode of an image written by [`Ledger::to_bytes`] over
    /// [`crate::DEFAULT_GENESIS`].
    ///
    /// Genesis bytes are not in the image. A ledger declared with other
    /// genesis bytes is decoded with [`Ledger::from_bytes_with_genesis`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_bytes_with_genesis(crate::DEFAULT_GENESIS, bytes)
    }

    /// Strict decode of an image written over `genesis`.
    ///
    /// On success the ledger re-encodes to `bytes`, every stored head
    /// matches the recomputed chain, and the header root is the final
    /// head. Runtime labels in the image are interned so the published
    /// `&'static str` fields stay valid.
    pub fn from_bytes_with_genesis(genesis: &[u8], bytes: &[u8]) -> Result<Self, DecodeError> {
        if bytes.len() < HEADER_LEN {
            return Err(DecodeError::ShortHeader);
        }
        if bytes[..4] != crate::MAGIC {
            return Err(DecodeError::BadMagic);
        }
        if bytes[4] != crate::VERSION {
            return Err(DecodeError::BadVersion);
        }
        let count = u64::from_le_bytes(bytes[5..13].try_into().expect("8 bytes"));
        let mut header_root: Digest = [0u8; 32];
        header_root.copy_from_slice(&bytes[13..45]);

        let mut ledger = Ledger::with_genesis(genesis);
        let mut pos = HEADER_LEN;
        let mut prev = ledger.root();
        let mut i: u64 = 0;
        while i < count {
            let index = i as usize;
            let row_len = read_u64(bytes, &mut pos, index)? as usize;
            let row = read_slice(bytes, &mut pos, row_len, index)?;
            let head_bytes = read_slice(bytes, &mut pos, 32, index)?;
            let mut stored: Digest = [0u8; 32];
            stored.copy_from_slice(head_bytes);

            let receipt = decode_receipt(row).ok_or(DecodeError::InvalidRecord { index })?;
            if receipt.seq != i {
                return Err(DecodeError::InvalidRecord { index });
            }
            if receipt.encode_vec() != row {
                return Err(DecodeError::InvalidRecord { index });
            }
            let recomputed = next_head(crate::DOMAIN, &prev, &receipt);
            if recomputed != stored {
                return Err(DecodeError::BrokenChain { index });
            }
            ledger.restore_entry(Entry {
                receipt,
                head: stored,
            });
            prev = stored;
            i += 1;
        }
        if pos != bytes.len() {
            return Err(DecodeError::TrailingBytes);
        }
        if prev != header_root {
            return Err(DecodeError::RootMismatch);
        }
        Ok(ledger)
    }
}

fn read_u64(bytes: &[u8], pos: &mut usize, index: usize) -> Result<u64, DecodeError> {
    let slice = read_slice(bytes, pos, 8, index)?;
    Ok(u64::from_le_bytes(slice.try_into().expect("8 bytes")))
}

fn read_slice<'a>(
    bytes: &'a [u8],
    pos: &mut usize,
    len: usize,
    index: usize,
) -> Result<&'a [u8], DecodeError> {
    let end = pos
        .checked_add(len)
        .ok_or(DecodeError::Truncated { index: Some(index) })?;
    if end > bytes.len() {
        return Err(DecodeError::Truncated { index: Some(index) });
    }
    let slice = &bytes[*pos..end];
    *pos = end;
    Ok(slice)
}

fn decode_receipt(row: &[u8]) -> Option<Receipt> {
    let mut cur = RowCursor { row, pos: 0 };
    if cur.take(5)? != b"RCPT1" {
        return None;
    }
    let seq = cur.u64()?;
    let actor = intern_label(cur.str()?);
    let action_kind = intern_label(cur.str()?);
    if actor.is_empty() || action_kind.is_empty() {
        return None;
    }
    let mut payload_digest = [0u8; 32];
    payload_digest.copy_from_slice(cur.take(32)?);
    let verdict = decode_verdict(&mut cur)?;
    let timestamp_logical = cur.u64()?;
    let locus = decode_locus(&mut cur)?;
    if cur.pos != row.len() {
        return None;
    }
    Some(Receipt {
        seq,
        actor,
        action_kind,
        payload_digest,
        verdict,
        timestamp_logical,
        locus,
    })
}

fn decode_verdict(cur: &mut RowCursor<'_>) -> Option<Verdict> {
    match cur.u8()? {
        0 => Some(Verdict::Accept),
        1 => {
            let idx = cur.u8()? as usize;
            let why = *Refusal::ALL.get(idx)?;
            let cert = match cur.u8()? {
                0 => None,
                1 => Some(decode_cert(cur)?),
                _ => return None,
            };
            Some(Verdict::Refuse { why, cert })
        }
        2 => Some(Verdict::Inconclusive),
        3 => Some(Verdict::CouldNotLook),
        _ => None,
    }
}

fn decode_cert(cur: &mut RowCursor<'_>) -> Option<Cert> {
    let kind = intern_label(cur.str()?);
    let unit = intern_label(cur.str()?);
    let rule = match cur.u8()? {
        0 => None,
        1 => Some(intern_label(cur.str()?)),
        _ => return None,
    };
    let num = cur.i64()?;
    let den = cur.u64()?;
    let bound = Value::ratio(num, den)?;
    Some(Cert {
        kind,
        unit,
        bound,
        rule,
    })
}

fn decode_locus(cur: &mut RowCursor<'_>) -> Option<Option<WhereMeasured>> {
    match cur.u8()? {
        0 => Some(None),
        1 => {
            let channel = decode_opt_u32(cur)?;
            let frame = decode_opt_u64(cur)?;
            Some(Some(WhereMeasured { channel, frame }))
        }
        _ => None,
    }
}

fn decode_opt_u32(cur: &mut RowCursor<'_>) -> Option<Option<u32>> {
    match cur.u8()? {
        0 => Some(None),
        1 => Some(Some(cur.u32()?)),
        _ => None,
    }
}

fn decode_opt_u64(cur: &mut RowCursor<'_>) -> Option<Option<u64>> {
    match cur.u8()? {
        0 => Some(None),
        1 => Some(Some(cur.u64()?)),
        _ => None,
    }
}

struct RowCursor<'a> {
    row: &'a [u8],
    pos: usize,
}

impl<'a> RowCursor<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(len)?;
        if end > self.row.len() {
            return None;
        }
        let slice = &self.row[self.pos..end];
        self.pos = end;
        Some(slice)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn i64(&mut self) -> Option<i64> {
        Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn str(&mut self) -> Option<&'a str> {
        let len = self.u32()? as usize;
        let bytes = self.take(len)?;
        core::str::from_utf8(bytes).ok()
    }
}

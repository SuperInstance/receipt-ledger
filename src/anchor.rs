//! Canonical traveling form of an out-of-band [`Anchor`].
//!
//! The 0.1.0 ledger image leaves the anchor out of band. This sidecar is
//! the canonical bytes a third party can carry beside that image:
//!
//! ```text
//! magic            4 bytes  b"RLAN"
//! version          u8       1
//! genesis_sha256   32 bytes
//! records          u64 LE
//! head             32 bytes
//! ```
//!
//! Genesis *bytes* are not in the sidecar. The sidecar carries the same
//! three fields [`Anchor`] already names: the genesis digest, the record
//! count, and the head.

use honest_core::{Anchor, Digest};

/// Magic at the start of every anchor sidecar.
pub const ANCHOR_MAGIC: [u8; 4] = *b"RLAN";

/// Sidecar encoding version.
pub const ANCHOR_VERSION: u8 = 1;

/// Exact sidecar length in bytes.
pub const ANCHOR_LEN: usize = 4 + 1 + 32 + 8 + 32;

/// Why [`anchor_from_bytes`] refused a sidecar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorError {
    /// Input shorter than [`ANCHOR_LEN`].
    Truncated,
    /// Bytes remain after the sidecar.
    TrailingBytes,
    /// Magic is not [`ANCHOR_MAGIC`].
    BadMagic,
    /// Version is not [`ANCHOR_VERSION`].
    BadVersion,
}

impl core::fmt::Display for AnchorError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Truncated => f.write_str("anchor sidecar is truncated"),
            Self::TrailingBytes => f.write_str("anchor sidecar has trailing bytes"),
            Self::BadMagic => f.write_str("anchor sidecar magic is not RLAN"),
            Self::BadVersion => f.write_str("anchor sidecar version is not 1"),
        }
    }
}

impl std::error::Error for AnchorError {}

/// Encode `anchor` as the canonical sidecar.
pub fn anchor_to_bytes(anchor: &Anchor) -> [u8; ANCHOR_LEN] {
    let mut out = [0u8; ANCHOR_LEN];
    out[..4].copy_from_slice(&ANCHOR_MAGIC);
    out[4] = ANCHOR_VERSION;
    out[5..37].copy_from_slice(&anchor.genesis_sha256);
    out[37..45].copy_from_slice(&anchor.records.to_le_bytes());
    out[45..77].copy_from_slice(&anchor.head);
    out
}

/// Strict decode of an anchor sidecar. Refuses bad magic, bad version,
/// truncation, and trailing bytes.
pub fn anchor_from_bytes(bytes: &[u8]) -> Result<Anchor, AnchorError> {
    if bytes.len() < ANCHOR_LEN {
        return Err(AnchorError::Truncated);
    }
    if bytes.len() > ANCHOR_LEN {
        return Err(AnchorError::TrailingBytes);
    }
    if bytes[..4] != ANCHOR_MAGIC {
        return Err(AnchorError::BadMagic);
    }
    if bytes[4] != ANCHOR_VERSION {
        return Err(AnchorError::BadVersion);
    }
    let mut genesis_sha256 = [0u8; 32];
    genesis_sha256.copy_from_slice(&bytes[5..37]);
    let records = u64::from_le_bytes(bytes[37..45].try_into().expect("8 bytes"));
    let mut head: Digest = [0u8; 32];
    head.copy_from_slice(&bytes[45..77]);
    Ok(Anchor {
        genesis_sha256,
        records,
        head,
    })
}

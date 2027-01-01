//! # receipt-ledger
//!
//! A provable, human-readable audit ledger for automated actions.
//!
//! Every action an automated system takes becomes one [`Receipt`]: who acted
//! ([`Receipt::actor`]), what kind of action it was ([`Receipt::action_kind`]),
//! the digest of the payload, the decision that came with it (an
//! [`honest_core::Verdict`]), a logical timestamp (a weight-journal [`Hlc`]
//! word), and optionally where it was measured (an [`honest_core::WhereMeasured`]
//! locus). Receipts are appended to a [`Ledger`], a hash chain built on
//! `honest_core`'s domain-separated SHA-256 chain — the chain the rest of the
//! honest building blocks stand on. This crate composes those primitives; it
//! does not reimplement them.
//!
//! Three properties, one artifact:
//!
//! - **Provable**: [`Ledger::verify`] replays the chain and names the *first
//!   bad record* by exact index ([`VerifyFault::Record`]); with an
//!   [`honest_core::Anchor`] read out of band, a consistent rewrite of the
//!   whole log fails too ([`VerifyFault::End`]).
//! - **Human-readable**: [`Ledger::to_text`] renders one plain-language audit
//!   line per receipt — "scout did read-sensor: accepted; at logical-time
//!   1700000000000:0; payload digest …; chain head …".
//! - **Replayable**: [`replay`] re-derives the chain from an event sequence,
//!   and [`replay_checked`] asserts root and byte equality against the
//!   original ledger.
//!
//! The encoding is canonical: a version tag (`RCPT1`), length-prefixed UTF-8,
//! little-endian integers, and no floats anywhere — the same conventions the
//! family's certificate rows use.
//!
//! ## What this does not do
//!
//! - Without an anchor it checks internal consistency only, and says so
//!   ([`honest_core::Outcome::Unanchored`]): a consistent rewrite of the whole
//!   log also passes. Report that as `OK-UNANCHORED`, never as a plain OK.
//! - [`Ledger::from_bytes`] strictly decodes an exported image and names the
//!   exact record index when a row or a stored head is bad. Genesis bytes
//!   stay out of band, as they are in the 0.1.0 image.
//! - It emits a `verdict-log/run/v1` stream (`docs/verdict-log-mapping.md`)
//!   without depending on that crate, whose current MSRV is above this
//!   crate's. An unanchored stream is `no_verdict` and says `OK-UNANCHORED`.
//!
//! ```
//! use receipt_ledger::{payload_sha256, Hlc, Ledger, Receipt, Verdict, WhereMeasured};
//!
//! let mut ledger = Ledger::new();
//! let ts = Hlc::new(1_700_000_000_000, 0).unwrap().0;
//! let receipt = Receipt::new(
//!     "scout",
//!     "read-sensor",
//!     payload_sha256(b"sensor-frame-0"),
//!     Verdict::Accept,
//!     ts,
//!     Some(WhereMeasured::channel_only(2)),
//! );
//! ledger.push(receipt).unwrap();
//!
//! // verify against an anchor read out of band
//! let anchor = ledger.anchor();
//! assert!(ledger.verify(Some(&anchor)).is_ok());
//!
//! // and read it as a human
//! print!("{}", ledger.to_text());
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod anchor;
pub mod decode;
pub mod intern;
pub mod ledger;
pub mod receipt;
pub mod render;
pub mod replay;
#[cfg(feature = "sig")]
pub mod sig;
pub mod vlog;

pub use anchor::{
    anchor_from_bytes, anchor_to_bytes, AnchorError, ANCHOR_LEN, ANCHOR_MAGIC, ANCHOR_VERSION,
};
pub use decode::DecodeError;
pub use honest_core::{
    Anchor, Cert, Digest, Outcome, Refusal, Sha256, Value, Verdict, WhereMeasured,
};
pub use intern::intern_label;
pub use ledger::{Entry, Ledger, OrderedPushError, PushError, VerifyFault};
pub use receipt::{payload_sha256, Receipt};
pub use render::digest_hex;
pub use replay::{replay, replay_checked, ReplayError};
#[cfg(feature = "sig")]
pub use sig::{
    public_key, sign_verdict_log_stream, verify_verdict_log_stream, SigError, STREAM_PAYLOAD_TYPE,
};
pub use vlog::{reemit_verdict_log, rfc3339_from_ms, VlogError, TARGET_SCHEMA};
pub use weight_journal::record::Hlc;

/// Domain separator for this ledger's chain. Changing it changes every head
/// (family convention: domain-separated SHA-256 chains).
pub const DOMAIN: &[u8] = b"receipt-ledger/v1";

/// The genesis bytes a default [`Ledger::new`] declares.
pub const DEFAULT_GENESIS: &[u8] = b"receipt-ledger/v1/genesis";

/// Magic at the start of every exported ledger image
/// ([`Ledger::to_bytes`]).
pub const MAGIC: [u8; 4] = *b"RLDG";

/// Encoding version written by [`Ledger::to_bytes`].
pub const VERSION: u8 = 1;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

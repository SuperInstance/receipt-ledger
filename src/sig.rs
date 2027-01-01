//! Optional DSSE sidecar over a verdict-log stream.
//!
//! Compiled only with feature `sig`. The default JSONL stream is unchanged.
//! Signing uses published determinism-cert 0.2.0: `envelope::sign_envelope`
//! and `envelope::authenticate_with_key`. The sidecar payload is the exact
//! stream bytes.

use determinism_cert::base64;
use determinism_cert::envelope::{authenticate_with_key, sign_envelope};
use determinism_cert::json::{parse_json, Json};

/// DSSE payload type for a receipt-ledger verdict-log stream.
pub const STREAM_PAYLOAD_TYPE: &str = "application/vnd.receipt-ledger.verdict-log-stream";

/// Why a stream sidecar could not be signed or verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigError {
    /// What the sign or verify step refused.
    pub detail: String,
}

impl core::fmt::Display for SigError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.detail)
    }
}

impl std::error::Error for SigError {}

fn err(detail: impl Into<String>) -> SigError {
    SigError {
        detail: detail.into(),
    }
}

/// Derive the 32-byte public key from a 32-byte Ed25519 secret seed.
pub fn public_key(secret: &[u8; 32]) -> [u8; 32] {
    determinism_cert::ed25519::public_key(secret)
}

/// Sign `stream` and return a canonical DSSE sidecar.
///
/// The sidecar payload is the exact stream bytes. The default JSONL is not
/// modified.
pub fn sign_verdict_log_stream(stream: &str, secret: &[u8; 32]) -> Result<String, SigError> {
    let env = Json::Obj(vec![
        (
            "payloadType".to_string(),
            Json::Str(STREAM_PAYLOAD_TYPE.to_string()),
        ),
        (
            "payload".to_string(),
            Json::Str(base64::encode(stream.as_bytes())),
        ),
        ("signatures".to_string(), Json::Arr(Vec::new())),
    ]);
    let signed = sign_envelope(&env, secret).map_err(err)?;
    Ok(signed.canonical())
}

/// Verify that `sidecar` authenticates `stream` under `pk`.
///
/// The presented stream bytes must equal the signed payload, and
/// `authenticate_with_key` must return `verified`.
pub fn verify_verdict_log_stream(
    stream: &str,
    sidecar: &str,
    pk: &[u8; 32],
) -> Result<(), SigError> {
    let env = parse_json(sidecar).map_err(|e| err(format!("sidecar is not JSON: {e}")))?;
    let payload_type = env
        .get("payloadType")
        .and_then(|v| v.as_str())
        .ok_or_else(|| err("sidecar payloadType is missing"))?;
    if payload_type != STREAM_PAYLOAD_TYPE {
        return Err(err("sidecar payloadType is not a verdict-log stream"));
    }
    let payload_b64 = env
        .get("payload")
        .and_then(|v| v.as_str())
        .ok_or_else(|| err("sidecar payload is missing"))?;
    let body = base64::decode(payload_b64).map_err(|e| err(format!("sidecar payload: {e}")))?;
    if body != stream.as_bytes() {
        return Err(err(
            "presented stream does not match the signed payload".to_string()
        ));
    }
    match authenticate_with_key(&env, pk) {
        "verified" => Ok(()),
        other => Err(err(format!("signature refused: {other}"))),
    }
}

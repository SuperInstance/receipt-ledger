//! Emit a ledger as a `verdict-log/run/v1` JSONL stream.
//!
//! The published verdict-log crate requires a newer MSRV than this crate,
//! so this module writes the CheckRun shape by hand. It does not depend on
//! that crate. The mapping is in `docs/verdict-log-mapping.md`.
//!
//! Line 0 describes the ledger. Each later line describes one receipt.
//! An unanchored consistent ledger is `no_verdict`, and the diagnostic
//! says `OK-UNANCHORED`. It is never `pass`. An empty ledger is status
//! `not_run`.

use honest_core::{Anchor, Outcome, Sha256, Verdict};
use weight_journal::record::Hlc;

use crate::ledger::{Ledger, VerifyFault};
use crate::render::digest_hex;

/// Schema identifier this emitter targets.
pub const TARGET_SCHEMA: &str = "verdict-log/run/v1";

/// Why a verdict-log stream could not be re-emitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VlogError {
    /// What the re-emit refused.
    pub detail: String,
}

impl core::fmt::Display for VlogError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.detail)
    }
}

impl std::error::Error for VlogError {}

/// RFC 3339 UTC timestamp from milliseconds since the Unix epoch.
///
/// Seconds resolution. Sub-second digits are truncated.
pub fn rfc3339_from_ms(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

/// Howard Hinnant's `civil_from_days`.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (y + i64::from(m <= 2), m, d)
}

fn sha256_hex(bytes: &[u8]) -> String {
    digest_hex(&Sha256::digest_parts(&[bytes]))
}

fn verdict_token(verdict: &Verdict) -> &'static str {
    verdict.code()
}

#[derive(Clone, Copy)]
enum ChainView {
    Empty,
    Anchored,
    Unanchored,
    Fault { checked: u64, fault: VerifyFault },
}

fn chain_view(ledger: &Ledger, anchor: Option<&Anchor>) -> ChainView {
    if ledger.is_empty() {
        return ChainView::Empty;
    }
    match ledger.verify(anchor) {
        Ok(Outcome::Anchored { .. }) => ChainView::Anchored,
        Ok(Outcome::Unanchored { .. }) => ChainView::Unanchored,
        Err(fault) => {
            let checked = match fault {
                VerifyFault::Genesis => 0,
                VerifyFault::Record { index, .. } => index as u64,
                VerifyFault::End { .. } => ledger.len() as u64,
            };
            ChainView::Fault { checked, fault }
        }
    }
}

impl Ledger {
    /// One canonical `verdict-log/run/v1` CheckRun for this ledger.
    pub fn verdict_log_run(&self, anchor: Option<&Anchor>) -> String {
        render_run(&run_check(self, anchor))
    }

    /// JSONL stream: the ledger CheckRun, then one CheckRun per receipt.
    ///
    /// An empty ledger emits the run line only. The returned string ends
    /// with a newline.
    pub fn verdict_log_stream(&self, anchor: Option<&Anchor>) -> String {
        let mut out = self.verdict_log_run(anchor);
        out.push('\n');
        if self.is_empty() {
            return out;
        }
        let view = chain_view(self, anchor);
        for index in 0..self.len() {
            out.push_str(&render_run(&record_check(self, index, anchor, view)));
            out.push('\n');
        }
        out
    }
}

/// Parse a stream this crate emitted and write it back in canonical form.
///
/// The result is byte-identical to the input when the input is a canonical
/// stream. A malformed stream is refused.
pub fn reemit_verdict_log(stream: &str) -> Result<String, VlogError> {
    let mut out = String::new();
    let mut lines = 0u64;
    for line in stream.lines() {
        if line.is_empty() {
            return Err(VlogError {
                detail: "verdict-log stream has an empty line".to_string(),
            });
        }
        let value = parse_json(line)?;
        let run = check_from_json(&value)?;
        out.push_str(&render_run(&run));
        out.push('\n');
        lines += 1;
    }
    if lines == 0 {
        return Err(VlogError {
            detail: "verdict-log stream is empty".to_string(),
        });
    }
    if !stream.ends_with('\n') {
        out.pop();
    }
    Ok(out)
}

struct CheckRun {
    check: String,
    tool: String,
    tool_version: String,
    started_at: Option<String>,
    ended_at: Option<String>,
    exit_code: Option<i64>,
    status: String,
    cause: Option<String>,
    coverage_checked: u64,
    coverage_total: u64,
    diagnostic: String,
    artifact: String,
    artifact_digest: String,
    timeline: Vec<TimelineEvent>,
    extensions: Json,
}

struct TimelineEvent {
    at: Option<String>,
    event: String,
    detail: Option<String>,
}

fn run_check(ledger: &Ledger, anchor: Option<&Anchor>) -> CheckRun {
    let view = chain_view(ledger, anchor);
    let total = ledger.len() as u64;
    let (status, cause, checked, diagnostic) = match view {
        ChainView::Empty => (
            "not_run",
            Some("not_run"),
            0,
            "empty ledger: no records; 0/0; not_run".to_string(),
        ),
        ChainView::Anchored => (
            "pass",
            None,
            total,
            format!("{total}/{total} records; anchored; chain verified"),
        ),
        ChainView::Unanchored => (
            "no_verdict",
            Some("unsupported_construct"),
            total,
            format!(
                "{total}/{total} records; OK-UNANCHORED; internally consistent; no anchor was supplied"
            ),
        ),
        ChainView::Fault { checked, fault } => (
            "no_verdict",
            Some("broken_input"),
            checked,
            format!("{fault}; records {checked}/{total}"),
        ),
    };
    let started = ledger
        .get(0)
        .map(|entry| stamp(entry.receipt.timestamp_logical));
    let ended = if ledger.is_empty() {
        None
    } else {
        ledger
            .get(ledger.len() - 1)
            .map(|entry| stamp(entry.receipt.timestamp_logical))
    };
    let mut timeline = Vec::new();
    let mut verdicts = Vec::new();
    for (index, entry) in ledger.iter().enumerate() {
        let token = verdict_token(&entry.receipt.verdict);
        verdicts.push(token);
        timeline.push(TimelineEvent {
            at: Some(stamp(entry.receipt.timestamp_logical)),
            event: entry.receipt.action_kind.to_string(),
            detail: Some(format!(
                "record {index}; actor={}; seq={}; verdict={token}; payload={}",
                entry.receipt.actor,
                entry.receipt.seq,
                digest_hex(&entry.receipt.payload_digest)
            )),
        });
    }
    let anchor_state = if anchor.is_some() {
        "present"
    } else {
        "absent"
    };
    CheckRun {
        check: "receipt-ledger".to_string(),
        tool: "receipt-ledger".to_string(),
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        started_at: started,
        ended_at: ended,
        exit_code: None,
        status: status.to_string(),
        cause: cause.map(str::to_string),
        coverage_checked: checked,
        coverage_total: total,
        diagnostic,
        artifact: "receipt-ledger-encoding".to_string(),
        artifact_digest: format!("sha256:{}", sha256_hex(&ledger.to_bytes())),
        timeline,
        extensions: Json::Object(vec![(
            "receipt_ledger".to_string(),
            Json::Object(vec![
                ("count".to_string(), Json::UInt(total)),
                ("checked".to_string(), Json::UInt(checked)),
                ("total".to_string(), Json::UInt(total)),
                ("root".to_string(), Json::Str(digest_hex(&ledger.root()))),
                ("anchor".to_string(), Json::Str(anchor_state.to_string())),
                (
                    "verdicts".to_string(),
                    Json::Array(
                        verdicts
                            .into_iter()
                            .map(|token| Json::Str(token.to_string()))
                            .collect(),
                    ),
                ),
            ]),
        )]),
    }
}

fn record_check(
    ledger: &Ledger,
    index: usize,
    anchor: Option<&Anchor>,
    view: ChainView,
) -> CheckRun {
    let entry = ledger.get(index).expect("index inside the ledger");
    let token = verdict_token(&entry.receipt.verdict);
    let (status, cause, checked, diagnostic) = match view {
        ChainView::Anchored => (
            "pass",
            None,
            1,
            format!("record {index}; verdict={token}; anchored; 1/1"),
        ),
        ChainView::Unanchored => (
            "no_verdict",
            Some("unsupported_construct"),
            1,
            format!("record {index}; verdict={token}; OK-UNANCHORED; 1/1"),
        ),
        ChainView::Fault {
            checked: before,
            fault,
        } => {
            let named = match fault {
                VerifyFault::Record { index: bad, .. } => bad,
                VerifyFault::Genesis | VerifyFault::End { .. } => index,
            };
            if matches!(fault, VerifyFault::Record { index: bad, .. } if index < bad)
                && anchor.is_some()
                && (index as u64) < before
            {
                (
                    "pass",
                    None,
                    1,
                    format!("record {index}; verdict={token}; anchored prefix; 1/1"),
                )
            } else if matches!(fault, VerifyFault::Record { index: bad, .. } if index == bad) {
                (
                    "no_verdict",
                    Some("broken_input"),
                    0,
                    format!("record {index}; {fault}; 0/1"),
                )
            } else {
                (
                    "no_verdict",
                    Some("broken_input"),
                    0,
                    format!("record {index}; chain failed at record {named}; {fault}; 0/1"),
                )
            }
        }
        ChainView::Empty => (
            "not_run",
            Some("not_run"),
            0,
            "empty ledger: no records; 0/0; not_run".to_string(),
        ),
    };
    let at = stamp(entry.receipt.timestamp_logical);
    CheckRun {
        check: entry.receipt.action_kind.to_string(),
        tool: "receipt-ledger".to_string(),
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        started_at: None,
        ended_at: Some(at.clone()),
        exit_code: None,
        status: status.to_string(),
        cause: cause.map(str::to_string),
        coverage_checked: checked,
        coverage_total: 1,
        diagnostic,
        artifact: format!("receipt-{index}"),
        artifact_digest: format!("sha256:{}", sha256_hex(&entry.receipt.encode_vec())),
        timeline: vec![TimelineEvent {
            at: Some(at),
            event: entry.receipt.action_kind.to_string(),
            detail: Some(format!(
                "record {index}; actor={}; seq={}; verdict={token}; payload={}",
                entry.receipt.actor,
                entry.receipt.seq,
                digest_hex(&entry.receipt.payload_digest)
            )),
        }],
        extensions: Json::Object(vec![(
            "receipt_ledger_record".to_string(),
            Json::Object(vec![
                ("index".to_string(), Json::UInt(index as u64)),
                ("seq".to_string(), Json::UInt(entry.receipt.seq)),
                (
                    "actor".to_string(),
                    Json::Str(entry.receipt.actor.to_string()),
                ),
                (
                    "action_kind".to_string(),
                    Json::Str(entry.receipt.action_kind.to_string()),
                ),
                ("verdict".to_string(), Json::Str(token.to_string())),
                (
                    "payload_digest".to_string(),
                    Json::Str(digest_hex(&entry.receipt.payload_digest)),
                ),
                ("head".to_string(), Json::Str(digest_hex(&entry.head))),
            ]),
        )]),
    }
}

fn stamp(timestamp_logical: u64) -> String {
    rfc3339_from_ms(Hlc(timestamp_logical).physical_ms())
}

fn render_run(run: &CheckRun) -> String {
    let mut out = String::new();
    out.push('{');
    write_kv_str(&mut out, "check", &run.check);
    out.push(',');
    write_kv_str(&mut out, "tool", &run.tool);
    out.push(',');
    write_kv_str(&mut out, "tool_version", &run.tool_version);
    out.push(',');
    write_kv_opt_str(&mut out, "started_at", run.started_at.as_deref());
    out.push(',');
    write_kv_opt_str(&mut out, "ended_at", run.ended_at.as_deref());
    out.push(',');
    out.push_str("\"exit_code\":");
    match run.exit_code {
        Some(code) => out.push_str(&code.to_string()),
        None => out.push_str("null"),
    }
    out.push(',');
    write_kv_str(&mut out, "status", &run.status);
    out.push(',');
    write_kv_opt_str(&mut out, "cause", run.cause.as_deref());
    out.push(',');
    out.push_str("\"coverage\":{\"checked\":");
    out.push_str(&run.coverage_checked.to_string());
    out.push_str(",\"total\":");
    out.push_str(&run.coverage_total.to_string());
    out.push_str(",\"unit\":\"records\"}");
    out.push(',');
    out.push_str("\"peak_mem_bytes\":null");
    out.push(',');
    write_kv_str(&mut out, "diagnostic", &run.diagnostic);
    out.push(',');
    write_kv_str(&mut out, "artifact", &run.artifact);
    out.push(',');
    write_kv_str(&mut out, "artifact_digest", &run.artifact_digest);
    out.push(',');
    out.push_str("\"timeline\":[");
    for (i, event) in run.timeline.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('{');
        write_kv_opt_str(&mut out, "at", event.at.as_deref());
        out.push(',');
        write_kv_str(&mut out, "event", &event.event);
        out.push(',');
        write_kv_opt_str(&mut out, "detail", event.detail.as_deref());
        out.push('}');
    }
    out.push(']');
    out.push(',');
    out.push_str("\"extensions\":");
    write_json(&run.extensions, &mut out);
    out.push('}');
    out
}

fn write_kv_str(out: &mut String, key: &str, value: &str) {
    write_json_string(out, key);
    out.push(':');
    write_json_string(out, value);
}

fn write_kv_opt_str(out: &mut String, key: &str, value: Option<&str>) {
    write_json_string(out, key);
    out.push(':');
    match value {
        Some(value) => write_json_string(out, value),
        None => out.push_str("null"),
    }
}

fn write_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Json {
    Null,
    Bool(bool),
    Int(i64),
    UInt(u64),
    Str(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

fn write_json(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Int(n) => out.push_str(&n.to_string()),
        Json::UInt(n) => out.push_str(&n.to_string()),
        Json::Str(s) => write_json_string(out, s),
        Json::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Json::Object(fields) => {
            out.push('{');
            for (i, (key, item)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json_string(out, key);
                out.push(':');
                write_json(item, out);
            }
            out.push('}');
        }
    }
}

fn check_from_json(value: &Json) -> Result<CheckRun, VlogError> {
    let fields = match value {
        Json::Object(fields) => fields,
        _ => {
            return Err(VlogError {
                detail: "CheckRun is not an object".to_string(),
            })
        }
    };
    let coverage = match field(fields, "coverage")? {
        Json::Object(cov) => cov,
        _ => {
            return Err(VlogError {
                detail: "coverage is not an object".to_string(),
            })
        }
    };
    let timeline_value = field(fields, "timeline")?;
    let timeline_items = match timeline_value {
        Json::Array(items) => items,
        _ => {
            return Err(VlogError {
                detail: "timeline is not an array".to_string(),
            })
        }
    };
    let mut timeline = Vec::new();
    for item in timeline_items {
        let event_fields = match item {
            Json::Object(fields) => fields,
            _ => {
                return Err(VlogError {
                    detail: "timeline event is not an object".to_string(),
                })
            }
        };
        timeline.push(TimelineEvent {
            at: opt_str(field(event_fields, "at")?)?,
            event: req_str(field(event_fields, "event")?)?,
            detail: opt_str(field(event_fields, "detail")?)?,
        });
    }
    Ok(CheckRun {
        check: req_str(field(fields, "check")?)?,
        tool: req_str(field(fields, "tool")?)?,
        tool_version: req_str(field(fields, "tool_version")?)?,
        started_at: opt_str(field(fields, "started_at")?)?,
        ended_at: opt_str(field(fields, "ended_at")?)?,
        exit_code: opt_i64(field(fields, "exit_code")?)?,
        status: req_str(field(fields, "status")?)?,
        cause: opt_str(field(fields, "cause")?)?,
        coverage_checked: req_u64(field(coverage, "checked")?)?,
        coverage_total: req_u64(field(coverage, "total")?)?,
        diagnostic: req_str(field(fields, "diagnostic")?)?,
        artifact: req_str(field(fields, "artifact")?)?,
        artifact_digest: req_str(field(fields, "artifact_digest")?)?,
        timeline,
        extensions: field(fields, "extensions")?.clone(),
    })
}

fn field<'a>(fields: &'a [(String, Json)], key: &str) -> Result<&'a Json, VlogError> {
    fields
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
        .ok_or_else(|| VlogError {
            detail: format!("missing field {key}"),
        })
}

fn req_str(value: &Json) -> Result<String, VlogError> {
    match value {
        Json::Str(s) => Ok(s.clone()),
        _ => Err(VlogError {
            detail: "expected string".to_string(),
        }),
    }
}

fn opt_str(value: &Json) -> Result<Option<String>, VlogError> {
    match value {
        Json::Null => Ok(None),
        Json::Str(s) => Ok(Some(s.clone())),
        _ => Err(VlogError {
            detail: "expected string or null".to_string(),
        }),
    }
}

fn req_u64(value: &Json) -> Result<u64, VlogError> {
    match value {
        Json::UInt(n) => Ok(*n),
        Json::Int(n) if *n >= 0 => Ok(*n as u64),
        _ => Err(VlogError {
            detail: "expected unsigned integer".to_string(),
        }),
    }
}

fn opt_i64(value: &Json) -> Result<Option<i64>, VlogError> {
    match value {
        Json::Null => Ok(None),
        Json::Int(n) => Ok(Some(*n)),
        Json::UInt(n) if *n <= i64::MAX as u64 => Ok(Some(*n as i64)),
        _ => Err(VlogError {
            detail: "expected integer or null".to_string(),
        }),
    }
}

fn parse_json(text: &str) -> Result<Json, VlogError> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = parser.value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(VlogError {
            detail: "trailing bytes after JSON value".to_string(),
        });
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while let Some(b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn value(&mut self) -> Result<Json, VlogError> {
        self.skip_ws();
        match self.bytes.get(self.pos) {
            Some(b'n') => self.literal(b"null", Json::Null),
            Some(b't') => self.literal(b"true", Json::Bool(true)),
            Some(b'f') => self.literal(b"false", Json::Bool(false)),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'[') => self.array(),
            Some(b'{') => self.object(),
            Some(b'-') | Some(b'0'..=b'9') => self.number(),
            _ => Err(VlogError {
                detail: "expected JSON value".to_string(),
            }),
        }
    }

    fn literal(&mut self, lit: &[u8], value: Json) -> Result<Json, VlogError> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(value)
        } else {
            Err(VlogError {
                detail: "invalid JSON literal".to_string(),
            })
        }
    }

    fn string(&mut self) -> Result<String, VlogError> {
        self.pos += 1;
        let mut out = String::new();
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = *self.bytes.get(self.pos).ok_or_else(|| VlogError {
                        detail: "unterminated escape".to_string(),
                    })?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = self.bytes.get(self.pos..self.pos + 4).ok_or_else(|| {
                                VlogError {
                                    detail: "short unicode escape".to_string(),
                                }
                            })?;
                            let text = core::str::from_utf8(hex).map_err(|_| VlogError {
                                detail: "bad unicode escape".to_string(),
                            })?;
                            let code = u32::from_str_radix(text, 16).map_err(|_| VlogError {
                                detail: "bad unicode escape".to_string(),
                            })?;
                            let ch = char::from_u32(code).ok_or_else(|| VlogError {
                                detail: "bad unicode scalar".to_string(),
                            })?;
                            out.push(ch);
                            self.pos += 4;
                        }
                        _ => {
                            return Err(VlogError {
                                detail: "unknown escape".to_string(),
                            })
                        }
                    }
                }
                _ => {
                    let start = self.pos - 1;
                    let width = utf8_width(b);
                    let end = start + width;
                    let slice = self.bytes.get(start..end).ok_or_else(|| VlogError {
                        detail: "truncated UTF-8".to_string(),
                    })?;
                    let text = core::str::from_utf8(slice).map_err(|_| VlogError {
                        detail: "invalid UTF-8".to_string(),
                    })?;
                    out.push_str(text);
                    self.pos = end;
                }
            }
        }
        Err(VlogError {
            detail: "unterminated string".to_string(),
        })
    }

    fn array(&mut self) -> Result<Json, VlogError> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Array(items));
                }
                _ => {
                    return Err(VlogError {
                        detail: "expected comma or end of array".to_string(),
                    })
                }
            }
        }
    }

    fn object(&mut self) -> Result<Json, VlogError> {
        self.pos += 1;
        let mut fields = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(Json::Object(fields));
        }
        loop {
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b'"') {
                return Err(VlogError {
                    detail: "expected object key".to_string(),
                });
            }
            let key = self.string()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err(VlogError {
                    detail: "expected colon".to_string(),
                });
            }
            self.pos += 1;
            let value = self.value()?;
            fields.push((key, value));
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(fields));
                }
                _ => {
                    return Err(VlogError {
                        detail: "expected comma or end of object".to_string(),
                    })
                }
            }
        }
    }

    fn number(&mut self) -> Result<Json, VlogError> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        let digits_at = self.pos;
        while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.pos == digits_at {
            return Err(VlogError {
                detail: "expected digits".to_string(),
            });
        }
        if matches!(
            self.bytes.get(self.pos),
            Some(b'.') | Some(b'e') | Some(b'E')
        ) {
            return Err(VlogError {
                detail: "floating-point JSON is refused".to_string(),
            });
        }
        let text = core::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| VlogError {
            detail: "invalid number".to_string(),
        })?;
        if text.starts_with('-') {
            let n = text.parse::<i64>().map_err(|_| VlogError {
                detail: "integer out of range".to_string(),
            })?;
            Ok(Json::Int(n))
        } else {
            let n = text.parse::<u64>().map_err(|_| VlogError {
                detail: "integer out of range".to_string(),
            })?;
            Ok(Json::UInt(n))
        }
    }
}

fn utf8_width(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first & 0xe0 == 0xc0 {
        2
    } else if first & 0xf0 == 0xe0 {
        3
    } else {
        4
    }
}

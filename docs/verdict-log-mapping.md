# verdict-log/run/v1 mapping for receipt-ledger

Stage 1 documents the mapping from a receipt-ledger run onto the
`verdict-log/run/v1` `CheckRun` shape **without depending on the `verdict-log`
crate**. That crate's current release (0.1.4) is edition 2024 / MSRV 1.85,
which is above this crate's MSRV 1.70; depending on it would break the MSRV
gate. The precedent is `weight-journal`'s adapter, which emits the same shape
with the same 14 core keys and the same justification table.

Schema keys (all 14 always present, canonical order, plus optional
`extensions`): `check`, `tool`, `tool_version`, `started_at`, `ended_at`,
`exit_code`, `status`, `cause`, `coverage`, `peak_mem_bytes`, `diagnostic`,
`artifact`, `artifact_digest`, `timeline`, optional `extensions`.

## Run record (one CheckRun per ledger)

| verdict-log key | receipt-ledger source | Notes |
|---|---|---|
| `check` | constant `"receipt-ledger"` | check label |
| `tool` | constant `"receipt-ledger"` | |
| `tool_version` | crate version (`env!("CARGO_PKG_VERSION")` at emit time) | |
| `started_at` | RFC3339 of first receipt's HLC physical ms | `null` when the ledger is empty |
| `ended_at` | RFC3339 of last receipt's HLC physical ms | `null` when empty; sub-second digits truncated |
| `exit_code` | `null` | a ledger is not a process |
| `status` | `pass` when `verify(anchor)` is `Anchored` | `no_verdict` when verification fails or the ledger is empty |
| `cause` | `broken_input` for a failed verify; `not_run` for an empty ledger; `null` otherwise | a tampered or truncated ledger is malformed input, never a `reject` |
| `coverage` | `{checked, total, unit: "records"}` with checked = total = `Ledger::len()` | schema requires checked <= total |
| `peak_mem_bytes` | `null` | |
| `diagnostic` | record count, actor count, chain verdict, or the exact `VerifyFault` (record index + kind) | the first-bad-record index is the headline diagnostic |
| `artifact` | constant `"receipt-ledger-encoding"` | the artifact checked is the canonical export image |
| `artifact_digest` | `sha256:<hex>` of SHA-256 over `Ledger::to_bytes()` | convention `sha256:<64 hex>` |
| `timeline` | one `{at, event, detail}` per receipt: `at` = physical ms, `event` = action kind, `detail` = actor/seq/verdict/payload-digest summary | |
| `extensions` | `receipt_ledger: {count, root, anchor, verdicts}` | verdicts carry the honest-core code per record |

## Status mapping rules

1. `verify(anchor)` anchored-OK -> `pass`.
2. `verify(anchor)` fault -> `no_verdict` with cause `broken_input`; the
   diagnostic names the exact record index (or `seq 0` for genesis, or the end
   of the log). A broken chain is malformed input, never a `reject`: the
   checker examined the artifact and could not reach a verdict about it.
3. Empty ledger -> `no_verdict` with cause `not_run`.
4. Unanchored verification -> `no_verdict` with cause `unsupported_construct`
   is wrong; report it in `diagnostic` as `OK-UNANCHORED` and keep the status
   per rule 1/2 with the anchor availability stated. An unanchored pass is
   never reported as a plain OK.

## Verdict crosswalk (receipt verdict -> timeline detail)

| receipt-ledger verdict | timeline detail token |
|---|---|
| `Accept` | `verdict=ACCEPT` |
| `Refuse { why, .. }` | `verdict=<why.code()>` (closed vocabulary, e.g. `REFUSE-BUDGET`) |
| `Inconclusive` | `verdict=INCONCLUSIVE` |
| `CouldNotLook` | `verdict=COULD-NOT-LOOK` |

Stage 2 may add the emitting module (JSON built by hand, no serde) once the
MSRV question is settled; until then this table is the contract.

# PRE-REGISTRATION — receipt-ledger 0.2.1

Frozen: 2027-01-01T03:46:51Z, before any crate test of this 0.2.1 battery
ran, and before the verdict-log emitter was implemented.

The 0.2.0 kill text in `PRE-REGISTRATION.md` stays frozen. Existing tests,
goldens, wire bytes, and public APIs stay unchanged. This file is not
re-tuned after the first measurement.

Two-number law: every rate prints its denominator.

## Scope frozen here

Additive emitter only. A ledger's verdict-bearing records are rendered as a
`verdict-log/run/v1` JSONL stream. The emitter does not depend on the
`verdict-log` crate. The published verdict-log 0.1.4 CheckRun shape is the
format contract: all 14 core keys present, canonical key order, compact
JSON, optional `extensions` only when present.

Stream layout, frozen:

- Line 0 is one CheckRun for the whole ledger.
- Each following line is one CheckRun for one receipt, in ledger order.
- An empty ledger emits the run line only.

Existing `Ledger::verify`, `to_bytes`, `to_text`, decode, and goldens are
not changed.

## Status mapping, frozen

| case | status | cause |
|---|---|---|
| non-empty, `verify(Some(anchor))` returns Anchored | `pass` | null |
| empty ledger | `no_verdict` | `not_run` |
| verify fault | `no_verdict` | `broken_input` |
| non-empty, `verify(None)` returns Unanchored | `no_verdict` | `unsupported_construct` |

An unanchored consistent ledger is never `pass`. Its diagnostic contains
`OK-UNANCHORED`.

The 0.2.0 mapping note said `unsupported_construct` was the wrong cause for
the unanchored case, and did not name a replacement. The verdict-log cause
enum has no unanchored value. `not_run`, `broken_input`, `capacity`,
`version_skew`, `resource_limit`, and `operator_abort` misdescribe a
completed unanchored check. 0.2.1 therefore emits `no_verdict` with cause
`unsupported_construct`, and the diagnostic carries `OK-UNANCHORED`. Status
`pass` is reserved for an anchored verify.

A receipt whose verdict is a refusal is a recorded decision. It does not
make the CheckRun status `reject`. A broken chain is `no_verdict` with
cause `broken_input`, never `reject`.

On a verify fault at record `k`, the run diagnostic names `record k`.
Receipt lines before `k` may be `pass` only when an anchor was supplied and
those records verified. Receipt line `k` is `no_verdict` / `broken_input`
and names `record k`. Receipt lines after `k` are `no_verdict` /
`broken_input` and do not say `pass`.

Coverage unit is `records`. On success, checked/total is `n/n`. On a fault
at record `k`, checked/total is `k/n`. The diagnostic prints that pair.

## Fixture

The stage-1 seed ledger from `tests/common/mod.rs`: six receipts, golden
root `6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432`.

## 0.2.0 suite

Existing tests are not edited. After the 0.2.1 change they must still pass
38/38: 13 unit, 9 decode, 4 golden, 4 tamper, 3 replay, 3 negative,
2 doctest.

## New plants

| ID | Plant | Expected |
|---|---|---|
| V1 | Emit the seed ledger twice, with its anchor, and again without | two anchored emits byte-identical; two unanchored emits byte-identical; anchored run status `pass`; unanchored run status `no_verdict`, diagnostic contains `OK-UNANCHORED`, status is not `pass` |
| V2 | Re-parse each emitted stream and write it back in canonical form | re-emitted bytes equal the original. Print identical/streams |
| V3 | For each record index k in 0..6, tamper that receipt's payload digest, emit with the original anchor | run line and receipt line k both name `record k`. Print named/planted |
| V4 | Consistent rewrite of seed records 0, 1, and 3 | with the original anchor: run status `no_verdict`, not `pass`. Without the anchor: run status `no_verdict`, diagnostic contains `OK-UNANCHORED`, not `pass` |
| V5 | Empty ledger | one line; status `no_verdict`; cause `not_run` |
| V6 | Seed receipt verdict tokens appear in the stream | `ACCEPT`, `REFUSE-BUDGET`, `REFUSE-RUNG`, `INCONCLUSIVE`, `COULD-NOT-LOOK` |

## Kill

The kill fires if any of the following holds. Kill text is frozen before
the run.

1. The 0.2.0 suite does not re-fire 38/38, or a golden, wire byte, or
   existing public API changes.
2. Two emits of the same ledger and anchor are not byte-identical, or a
   re-parse does not write the same bytes back.
3. A tampered record is not named at its exact index in the emitted log.
4. An unanchored consistent ledger, or a consistent rewrite, is emitted
   with run status `pass`.
5. A rate is printed without its denominator.
6. This kill text or the expected-verdict table is edited after the first
   measurement.

If the kill fires, the negative is the deliverable. The crate is not
retuned and re-scored under this preregistration.

## MSRV lock procedure

Declared MSRV is 1.70. The gate is `cargo +1.70.0 test --locked`.

If cargo 1.70 cannot read the lockfile because the lock version is newer
than that cargo understands:

1. Record the sha256 of `Cargo.lock`.
2. Move `Cargo.lock` aside to `Cargo.lock.msrv-aside`.
3. Run `cargo +1.70.0 test`.
4. Move `Cargo.lock.msrv-aside` back to `Cargo.lock`.
5. Recompute the sha256 and require it equals the recorded digest.

The aside copy is restored byte-identical. It is not deleted.

The lockfile written for this crate is generated with cargo 1.70 so the
lock stays version 3.

## What this registration does not measure

- Merge of concurrent ledgers.
- A signature over the verdict-log stream.
- Depending on the verdict-log crate.
- Genesis recovery from the image.

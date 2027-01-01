# PRE-REGISTRATION — receipt-ledger 0.2.2

Frozen: 2027-01-01T04:57:32Z, before any crate test of this 0.2.2 battery
ran, and before the empty-ledger status change was implemented.

The 0.2.0 kill text in `PRE-REGISTRATION.md` stays frozen. The 0.2.1 kill
text in `PRE-REGISTRATION-0.2.1.md` stays frozen and is not edited. The
0.2.1 negative stands: that freeze emitted empty-ledger status
`no_verdict` with cause `not_run`, and published verdict-log 0.1.4 refused
that pair. This file is a new registration. It is not re-tuned after the
first measurement.

Two-number law: every rate prints its denominator.

## Scope frozen here

The only behavior change is the empty-ledger CheckRun. Published
verdict-log 0.1.4 accepts status `not_run` with cause `not_run`,
`operator_abort`, or null. It rejects status `no_verdict` with cause
`not_run`.

0.2.2 emits the empty-ledger CheckRun with status `not_run` and cause
`not_run`. Cause stays `not_run` because that is the empty-ledger cause
already recorded in the 0.2.1 mapping, and the published checker accepts
that cause when the status is `not_run`. Cause `operator_abort` would
claim an operator stop that did not happen. Cause null is accepted by the
checker and is not used here.

The empty diagnostic stays `empty ledger: no records; 0/0; not_run`.
Coverage stays `0/0` with unit `records`. An empty ledger still emits the
run line only, and the stream still ends with a newline.

The unreachable empty record-line branch uses the same status and cause,
so the crate does not construct the refused pair. Empty streams still
emit no record line.

Every other 0.2.1 mapping stays:

| case | status | cause |
|---|---|---|
| non-empty, `verify(Some(anchor))` returns Anchored | `pass` | null |
| empty ledger | `not_run` | `not_run` |
| verify fault | `no_verdict` | `broken_input` |
| non-empty, `verify(None)` returns Unanchored | `no_verdict` | `unsupported_construct` |

An unanchored consistent ledger is never `pass`. Its diagnostic contains
`OK-UNANCHORED`. A receipt refusal is not `reject`. A broken chain is
`no_verdict` with cause `broken_input`, never `reject`.

JSONL shape stays: line 0 is the ledger CheckRun; each later line is one
receipt. RLDG v1 wire bytes and golden root
`6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432` stay
unchanged. The emitter still does not depend on the `verdict-log` crate.

## Suites

The original 0.2.0 suite must still pass 38/38: 13 unit, 9 decode,
4 golden, 4 tamper, 3 replay, 3 negative, 2 doctest.

The 0.2.1 vlog plants V1, V2, V3, V4, and V6 stay. V5 is the empty-ledger
plant. Under this registration its expected status is `not_run` and its
expected cause is `not_run`. The 0.2.1 freeze file is not edited to match.

## External format check

Published verdict-log 0.1.4 is an external checker, not a dependency.
These six streams are re-validated:

1. seed anchored
2. seed unanchored
3. tamper at record 2
4. consistent rewrite with the original anchor
5. consistent rewrite without an anchor
6. empty ledger

Each accepted stream must also re-parse through
`CheckRun::from_json_str` and `to_json` byte-identical. Target: 6/6
accepted.

## Kill

The kill fires if any of the following holds. Kill text is frozen before
the run.

1. The 0.2.0 suite does not re-fire 38/38, or a golden, wire byte, or
   existing public API changes.
2. Any 0.2.1 mapping other than the empty-ledger status changes.
3. The empty-ledger CheckRun is not status `not_run` with cause `not_run`.
4. Any of the six streams is refused by published verdict-log 0.1.4, or
   an accepted stream does not re-parse byte-identical.
5. An unanchored consistent ledger, or a consistent rewrite, is emitted
   with run status `pass`.
6. A tampered record is not named at its exact index in the emitted log.
7. A rate is printed without its denominator.
8. This kill text or the expected-verdict table is edited after the first
   measurement.
9. `PRE-REGISTRATION-0.2.1.md` is edited.

If the kill fires, the negative is the deliverable. The crate is not
retuned and re-scored under this preregistration.

## MSRV lock procedure

Declared MSRV is 1.70. The gate is `cargo +1.70.0 test --locked`.
The lockfile is generated with cargo 1.70 so the lock stays version 3.

## What this registration does not measure

- Merge of concurrent ledgers.
- A signature over the verdict-log stream.
- Depending on the verdict-log crate.
- Genesis recovery from the image.
- Widening the honest-core pin past `=0.1.2`.

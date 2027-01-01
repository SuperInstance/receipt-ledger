# receipt-ledger 0.2.0 — RESULTS

Provable, human-readable audit ledger. 0.2.0 adds strict decode of the 0.1.0
export image, an owned-string path that keeps the published `&'static str`
fields, an optional HLC order check that is OFF by default, and an anchor
sidecar. The 0.1.0 wire bytes, golden root, golden rendering, `PushError`
variants, and `VerifyFault` variants are unchanged.

PRE-REGISTRATION.md sha256
`356b82a1088192c660e490788685ca93bd7cd4e40259ae01cec103b7ab9abc35`, frozen
before the first 0.2.0 test run. Kill thresholds were not re-tuned.

## Composition (not duplication)

- `honest-core 0.1.2` (by version): domain-separated SHA-256 chain, verdict
  vocabulary, certs, locus. Decode recomputes heads with `next_head`.
- `weight-journal 0.1.2` (by version, `default-features = false`): `Hlc`
  words. `Journal::from_bytes` is the strict-decode precedent: bad magic,
  bad version, truncation, trailing bytes, and a fault at the exact index.
- Zero third-party dependencies.
- Constants unchanged: domain `receipt-ledger/v1`, default genesis
  `receipt-ledger/v1/genesis`, export magic `RLDG` v1, receipt tag `RCPT1`.
- New sidecar magic `RLAN` v1: genesis sha256, record count, head. 77 bytes.

## [measured] Test counts

`cargo test --locked` (stable 1.99.1): **38 passed, 0 failed** — 13 unit +
9 decode + 4 golden + 4 tamper + 3 replay + 3 negative + 2 doctests.

`cargo +1.70.0 test --locked`: **38 passed, 0 failed**.

`cargo +1.101.0 clippy --all-targets -- -D warnings`: clean.

`cargo fmt --check`: clean.

Stage-1 count was 29/29. The nine new tests are the decode suite. Existing
golden, tamper, replay, and negative tests were not edited.

## [measured] Golden chain root (unchanged)

- **root**: `6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432`
- **genesis sha256**: `f1c6f6a78691696ab7bf56cac9d3bbc8a2b631bce50a44eae4752c66fbaa8974`
- seed image length: 827 bytes
- `from_bytes(to_bytes(seed))` re-encoded to the same bytes and the same
  root: **1/1**

## [measured] Decode kills

Fixture: the stage-1 seed ledger, exported with `to_bytes`.

| campaign | caught/planted |
|---|---|
| exhaustive single-bit flips of the export image | **6616/6616** |
| seeded flips, seed `0x51ED1ED6E12C0FFE`, one bit per byte | **827/827** |
| record-local flips (row bytes and stored head) named at the exact index | **5872/5872** |
| truncation of the last byte | **1/1** |
| one trailing `0x00` byte | **1/1** |
| bad magic / bad version / short header | **1/1**, **1/1**, **1/1** |

Beside the existing encode-path number: **4336/4336**.

Consistent rewrite of seed records 0, 1, and 3, exported and decoded:

- decode of the rewritten image: **1/1**
- `verify(Some(&original_anchor))` refused: **1/1**
- `verify(None)` returned `Unanchored` and was reported `OK-UNANCHORED`: **1/1**

Existing kills, re-run and not re-tuned:

- encode-path flips localized to the exact record: **4336/4336**
- genesis flips caught at seq 0 with the anchor: **200/200**
- field tamps: **10/10**
- consistent rewrite fails `End { FinalHead }` with the anchor and returns
  `Unanchored` without it

**Kill criterion status: NOT triggered.**

## [measured] Owned labels, HLC check, anchor sidecar

- Runtime actor `runtime-scout` and action `runtime-read` survived push,
  export, and decode: **1/1**
- HLC check OFF, `push` accepted a strictly decreasing timestamp: **1/1**
- HLC check ON, `push_with_order` refused that timestamp and left length
  unchanged: **1/1**
- Anchor sidecar roundtrip: **1/1**
- Anchor sidecar with one trailing byte refused: **1/1**

## [measured] Sample consumer re-gate

`[patch.crates-io]` of receipt-ledger 0.2.0 was **not** selected by the
published requirements. Cargo treats `0.1.0` as `>=0.1.0, <0.2.0`, and
`=0.1.0` accepts only 0.1.0. With the consumers' own lockfiles, the patch
was unused and the suites compiled receipt-ledger 0.1.0.

Scratch copies, source pins left unchanged, receipt-ledger requirement
widened only in the scratch manifest, then patched to this candidate:

| consumer | scratch requirement | receipt-ledger compiled | tests |
|---|---|---|---|
| budget-meter 0.1.0 | `0.2.0` | 0.2.0 path | **57/57** |
| relay-receipt 0.1.1 | `=0.2.0` | 0.2.0 path | **26/26** |
| niche-lineage 0.1.0 | `=0.2.0`, sibling crates patched to scratch copies whose receipt-ledger requirement was also widened | 0.2.0 path | **14/14** |

Published and local source pins were not bumped.

## What stayed [design]

- Verdict-log/run/v1 emitter.
- Merge of concurrent ledgers.
- A freeing allocator for interned labels. Runtime labels are leaked once
  per distinct string and kept for the process lifetime, because the
  published fields are `&'static str`.
- `Ledger::push` still does not enforce HLC order. The check lives on
  `push_with_order` so `PushError` stays the two-variant enum that
  `origin-receipt` matches exhaustively.
- Genesis bytes are still absent from the export image. `from_bytes`
  assumes the default genesis.

## Honest limits

- Without an anchor, a consistent rewrite still verifies as
  `OK-UNANCHORED`. Decode accepts that rewritten image.
- A 0.2.0 crate is not selected by existing `0.1.0` or `=0.1.0`
  requirements. Consumers move only when their requirement is widened.
- This result does not publish the crate.

## Gates

| Gate | Result |
|---|---|
| `cargo test --locked` (stable 1.99.1) | 38/38 passed |
| `cargo +1.70.0 test --locked` | 38/38 passed |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `#![forbid(unsafe_code)]` | set |
| MSRV 1.70 | declared and tested |
| third-party deps | none |
| publish | not performed |

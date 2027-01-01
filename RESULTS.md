# receipt-ledger 0.2.2 — RESULTS

0.2.2 changes one mapping: the empty-ledger CheckRun is status `not_run`
with cause `not_run`. Every other 0.2.1 mapping, the RLDG v1 wire bytes,
the golden root, and the one-CheckRun-per-ledger plus one-line-per-receipt
JSONL shape stay. The 0.2.1 negative stands: that freeze emitted status
`no_verdict` with cause `not_run`, and published verdict-log 0.1.4 refused
the empty stream. `PRE-REGISTRATION-0.2.1.md` was not edited.

PRE-REGISTRATION-0.2.2.md sha256
`c5440bfe1da2a58f9255465ca93c5b91ad9b8cc50926f83c3d6a5f9da7001df3`, frozen
before the first 0.2.2 test run. Kill thresholds were not re-tuned.
PRE-REGISTRATION-0.2.1.md sha256 remains
`918ec283482bf35f78696cb72d74450bb339cd492fbd612957d8e8ef1ee70107`.

## [measured] 0.2.2 test counts

`cargo test --locked` (stable 1.99.1): **47 passed, 0 failed** — 13 unit +
9 decode + 4 golden + 4 tamper + 3 replay + 3 negative + 8 vlog + 3 doctests.

`cargo +1.70.0 test --locked`: **47 passed, 0 failed**.

`cargo +1.101.0 clippy --all-targets -- -D warnings`: clean.

`cargo fmt --check`: clean.

The original 38 re-fired: 13 unit + 9 decode + 4 golden + 4 tamper +
3 replay + 3 negative + 2 doctests. The 0.2.1 suite of 47 re-fired, with
V5 now asserting status `not_run` and cause `not_run`.

Golden root remains
`6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432`.

## [measured] 0.2.2 kills

| plant | result |
|---|---|
| original 0.2.0 suite | **38/38** |
| anchored two-run byte-identical | **1/1** |
| unanchored two-run byte-identical | **1/1** |
| unanchored run not `pass` | **1/1** |
| re-parse writes the same bytes | **2/2** streams |
| tampered record named at its exact index | **6/6** |
| consistent rewrite with the original anchor not `pass` | **1/1** |
| consistent rewrite without an anchor `OK-UNANCHORED` and not `pass` | **1/1** |
| empty ledger `not_run` / `not_run` | **1/1** |
| seed verdict tokens present, and no `reject` | **5/5** |

Existing decode and tamper kills re-fired: exhaustive decode flips
**6616/6616**, seeded decode flips **827/827**, record-local decode flips
**5872/5872**, encode-path flips **4336/4336**, genesis flips **200/200**.

**Frozen kill criterion status: NOT triggered.**

## [measured] Published verdict-log 0.1.4 format check

Published verdict-log 0.1.4 was used as an external checker. It is not a
dependency.

| stream | status / cause | `verdict-log validate` | identical/lines |
|---|---|---|---|
| seed anchored | `pass` / null | ok, 7 check(s), outcome passed | **7/7** |
| seed unanchored | `no_verdict` / `unsupported_construct` | ok, 7 check(s), outcome incomplete | **7/7** |
| tamper at record 2 | `no_verdict` / `broken_input` | ok, 7 check(s), outcome incomplete | **7/7** |
| rewrite with the original anchor | `no_verdict` / `broken_input` | ok, 7 check(s), outcome incomplete | **7/7** |
| rewrite without an anchor | `no_verdict` / `unsupported_construct` | ok, 7 check(s), outcome incomplete | **7/7** |
| empty ledger | `not_run` / `not_run` | ok, 1 check(s), outcome incomplete | **1/1** |

Accepted streams: **6/6**.

Empty stream sha256
`ca1300c4a0daee6d8d35bf1a57d68eea8c808bc7e0cea064030d82055c62d2dd`.
Seed anchored stream sha256
`935418344a9962cf7a404fe09c6b3c8771a5fda2ddf715109f020e83c2244bf3`.
The anchored stream hash differs from 0.2.1 because `tool_version` is
`0.2.2`. The chain golden root is unchanged.

## Model consult

Consulted `deepinfra/anthropic/claude-haiku-4-5` and
`deepinfra/google/gemini-3.5-flash` before the 0.2.2 freeze.

Claude recommended empty-ledger cause null, keeping the diagnostic `0/0`
and `not_run`, and leaving the unreachable empty record-line branch
untouched. Claude also claimed the golden root would change if the empty
CheckRun changed; the golden root is the chain root, not the JSONL hash.
Gemini recommended status `not_run` with cause `not_run` as the safest
pair, said cause null is more honest, warned not to classify a fault as
empty, and proposed a kill that the empty stream must validate.

What the consult changed: the freeze kept status `not_run` and cause
`not_run`, kept the diagnostic, and updated the unreachable empty
record-line branch to the same pair so the refused `no_verdict` /
`not_run` pair is never constructed. Cause null and cause
`operator_abort` were not used. The required status `not_run` was already
named by the task and by the published checker; the consult did not
change that status.

## What stayed [design]

- Merge of concurrent ledgers.
- A signature over the verdict-log stream.
- Depending on the verdict-log crate.
- A freeing allocator for interned labels.
- `Ledger::push` still does not enforce HLC order.
- Genesis bytes are still absent from the export image.
- Widening honest-core past `=0.1.2`.

## Honest limits

- Without an anchor, a consistent rewrite still verifies as
  `OK-UNANCHORED`. The emitter reports that as `no_verdict`, never `pass`.
- A 0.2.2 crate is not selected by existing 0.1.x requirements. Consumers
  move only when their requirement is widened. The 0.2.1 measurement
  stands: published budget-meter 0.2.0 cannot unify honest-core `=0.1.2`
  with `^0.1.3`. This 0.2.2 pass did not re-gate consumers.
- This result does not publish the crate.

## 0.2.2 gates

| Gate | Result |
|---|---|
| `cargo test --locked` (stable 1.99.1) | 47/47 passed |
| `cargo +1.70.0 test --locked` | 47/47 passed |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `#![forbid(unsafe_code)]` | set |
| MSRV 1.70 | declared and tested |
| third-party deps | none |
| publish | not performed |
| readiness | READY: published verdict-log 0.1.4 accepted 6/6 streams |

---

# receipt-ledger 0.2.1 — RESULTS

0.2.1 adds an additive `verdict-log/run/v1` emitter. The 0.2.0 wire bytes,
golden root, public verify/decode APIs, and the 0.2.0 suite are unchanged.
The 0.2.0 results below stay as measured for that release.

PRE-REGISTRATION-0.2.1.md sha256
`918ec283482bf35f78696cb72d74450bb339cd492fbd612957d8e8ef1ee70107`, frozen
before the first 0.2.1 test run. Kill thresholds were not re-tuned.

## [measured] 0.2.1 test counts

`cargo test --locked` (stable 1.99.1): **47 passed, 0 failed** — 13 unit +
9 decode + 4 golden + 4 tamper + 3 replay + 3 negative + 8 vlog + 3 doctests.

`cargo +1.70.0 test --locked`: **47 passed, 0 failed**.

`cargo +1.101.0 clippy --all-targets -- -D warnings`: clean.

`cargo fmt --check`: clean.

The original 38 re-fired: 13 unit + 9 decode + 4 golden + 4 tamper +
3 replay + 3 negative + 2 doctests. The new README doctest is the third
doctest. Existing test files were not edited.

## [measured] 0.2.1 kills

| plant | result |
|---|---|
| anchored two-run byte-identical | **1/1** |
| unanchored two-run byte-identical | **1/1** |
| unanchored run not `pass` | **1/1** |
| re-parse writes the same bytes | **2/2** streams |
| tampered record named at its exact index | **6/6** |
| consistent rewrite with the original anchor not `pass` | **1/1** |
| consistent rewrite without an anchor `OK-UNANCHORED` and not `pass` | **1/1** |
| empty ledger `no_verdict` / `not_run` | **1/1** |
| seed verdict tokens present, and no `reject` | **5/5** |

Existing decode and tamper kills re-fired: exhaustive decode flips
**6616/6616**, seeded decode flips **827/827**, record-local decode flips
**5872/5872**, encode-path flips **4336/4336**, genesis flips **200/200**.

**Frozen kill criterion status: NOT triggered.**

## [measured] Published verdict-log 0.1.4 format check

Published verdict-log 0.1.4 was built on stable and used as an external
checker. It is not a dependency.

| stream | `verdict-log validate` | identical/lines |
|---|---|---|
| seed anchored | ok, outcome passed | **7/7** |
| seed unanchored | ok, outcome incomplete | **7/7** |
| tamper at record 2 | ok, outcome incomplete | **7/7** |
| rewrite with the original anchor | ok, outcome incomplete | **7/7** |
| rewrite without an anchor | ok, outcome incomplete | **7/7** |
| empty ledger | refused: `no_verdict` cannot use cause `not_run` | refused |

Accepted streams: **5/6**. The empty-ledger pair is the frozen mapping.
The preregistration was not edited after this measurement.

Seed anchored stream sha256
`246a3ea90de598717821ffdfac83df8412007ac89cb032862b271a71993622bb`.

## [measured] Sample consumer re-gate

crates.io reverse dependencies measured **23/23** unique crates. The task
named 18. Published requirements do not select 0.2.1.

`[patch.crates-io]` of receipt-ledger 0.2.1 was unused against the published
manifests. budget-meter 0.2.0 stayed on receipt-ledger 0.1.0, **61/61**.
niche-lineage 0.1.0 stayed on receipt-ledger 0.1.0, **14/14**.

Scratch copies, source pins left unchanged, receipt-ledger requirement
widened only in the scratch manifest, then patched to this candidate:

| consumer | scratch requirement | receipt-ledger compiled | tests |
|---|---|---|---|
| budget-meter 0.2.0 | `0.2.1` | resolve failed | honest-core `=0.1.2` conflicts with budget-meter `^0.1.3` |
| budget-meter 0.1.0 | `0.2.1` | 0.2.1 path | **57/57** stable and **57/57** MSRV 1.70 |
| niche-lineage 0.1.0 | `=0.2.1`, sibling crates patched to scratch copies whose receipt-ledger requirement was also widened | 0.2.1 path | **14/14** stable and **14/14** MSRV 1.70 |

Published budget-meter is 0.2.0. That published crate requires honest-core
`^0.1.3`. This candidate still pins honest-core `=0.1.2`, the same pin
0.2.0 published. The sample named by the task therefore does not compile
against 0.2.1 until that pin conflict is resolved. budget-meter 0.1.0,
which pins honest-core `0.1.2`, did compile and re-fired 57/57.

constraint-gate 0.2.0 requires honest-core `^0.1.4`. That consumer was not
in the re-gate sample. The same pin conflict applies.

Published and local source pins were not bumped.

## Model consult

Claude Haiku recommended a per-receipt JSONL stream with no ledger run
line, and cause `not_run` for an unanchored ledger. Gemini Flash invented
status and cause values outside the schema, and said a per-receipt stream
violates the frozen one-CheckRun mapping. The emitter kept the ledger
CheckRun, added one line per receipt because the task asked for a record
stream, rejected `not_run` for a completed unanchored check, rejected the
invented schema values, and froze `no_verdict` with cause
`unsupported_construct` plus `OK-UNANCHORED`. A receipt refusal stays a
recorded decision. Records after a fault do not pass.

## What stayed [design]

- Empty-ledger status `not_run`, which published verdict-log 0.1.4 accepts
  and the frozen mapping does not emit.
- Merge of concurrent ledgers.
- A signature over the verdict-log stream.
- Depending on the verdict-log crate.
- A freeing allocator for interned labels.
- `Ledger::push` still does not enforce HLC order.
- Genesis bytes are still absent from the export image.
- Widening honest-core past `=0.1.2`.

## Honest limits

- Without an anchor, a consistent rewrite still verifies as
  `OK-UNANCHORED`. The emitter reports that as `no_verdict`, never `pass`.
- The empty-ledger stream matches the frozen mapping and is refused by
  published verdict-log 0.1.4.
- A 0.2.1 crate is not selected by existing requirements. Consumers move
  only when their requirement is widened. budget-meter 0.2.0 also cannot
  unify honest-core with this crate's `=0.1.2` pin.
- This result does not publish the crate.

## 0.2.1 gates

| Gate | Result |
|---|---|
| `cargo test --locked` (stable 1.99.1) | 47/47 passed |
| `cargo +1.70.0 test --locked` | 47/47 passed |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `#![forbid(unsafe_code)]` | set |
| MSRV 1.70 | declared and tested |
| third-party deps | none |
| publish | not performed |
| readiness | NOT-READY: empty stream refused by verdict-log 0.1.4 |

---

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

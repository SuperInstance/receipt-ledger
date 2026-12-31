# receipt-ledger 0.1.0 — Stage 1 RESULTS

A provable, human-readable audit ledger for automated actions. Stage 1: the
`Receipt` type with canonical encoding, the hash-chained `Ledger` with
first-bad-record localization, human-readable rendering, replay with
reproducibility assertion, and the soundness gates. `publish = false`.

## Composition (not duplication)

- `honest-core 0.1.2` (by version): the domain-separated SHA-256 chain
  (`Chain`/`Verifier`/`Row`/`Anchor`/`Outcome`/`Fault`), the `Verdict`/`Refusal`
  vocabulary (closed, 10 refusal codes), `Cert`/`Value`, and the `WhereMeasured`
  locus sidecar. The chain code is theirs; this crate stores receipts and
  delegates every recomputation to `honest_core::Verifier`.
- `weight-journal 0.1.2` (by version, `default-features = false`): the `Hlc`
  logical-time word convention (48-bit physical ms << 16 | 16-bit counter,
  join = max). Its `verify_chain` exact-index pattern is the localization model.
- `verdict-log` 0.1.4: NOT a dependency — its edition 2024 / MSRV 1.85 is above
  this crate's MSRV 1.70. The `verdict-log/run/v1` shape is mapped in
  `docs/verdict-log-mapping.md` (14 core keys), following weight-journal's
  map-without-depending precedent. See "Stage 2" below.
- Zero third-party dependencies (both deps have none either).
- Constants: domain `receipt-ledger/v1`, default genesis
  `receipt-ledger/v1/genesis`, export magic `RLDG` v1.

## [measured] Test counts

`cargo test` (stable 1.99.1): **29 passed, 0 failed** — 13 unit + 4 golden +
4 tamper + 3 replay + 3 negative + 2 doctests (lib example + README example).

`cargo +1.70.0 test`: **29 passed, 0 failed** (Cargo.lock moved aside for the
run, restored byte-identical afterwards; sha256
`66a874919b84dbc59e27aa36240353624f0a70914aaeb9beb9957b8d8189f8c2` before and
after).

## [measured] Golden chain root

Fixed seed: 6 events over the default genesis, covering all four verdict
shapes (accept; refuse-with-cert `REFUSE-BUDGET`; refuse `REFUSE-RUNG`;
inconclusive; could-not-look) and all four locus shapes.

- **root**: `6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432`
- **genesis sha256**: `f1c6f6a78691696ab7bf56cac9d3bbc8a2b631bce50a44eae4752c66fbaa8974`
- pinned in `tests/golden.rs` (root + full rendering text).

Sample rendered line (the differentiator vs opaque logs):

```text
#1 scout did store-cache: refused (REFUSE-BUDGET; cert budget/headroom 512/1); at logical-time 1700000000000:1; payload digest 626ddfc6…; chain head fe8c9064…
```

## [measured] Tamper-localization evidence (the pre-registered kill gate)

Exhaustive single-bit campaign (`honest_core::flip_campaign`) over every bit
of every record's canonical row bytes, verified through the family verifier
with the per-record stored head:

| record | row bytes | bit flips | result |
|---|---|---|---|
| 0 | 85 | 680 | all reported at exact index 0 |
| 1 | 120 | 960 | all reported at exact index 1 |
| 2 | 96 | 768 | all reported at exact index 2 |
| 3 | 80 | 640 | all reported at exact index 3 |
| 4 | 85 | 680 | all reported at exact index 4 |
| 5 | 76 | 608 | all reported at exact index 5 |
| **total** | 542 | **4336** | **4336/4336 localized to the exact record** |

Also measured:

- **200/200** genesis bit flips (25 bytes x 8) caught at seq 0 with the anchor
  (`VerifyFault::Genesis`); without the anchor the rewritten genesis is
  internally consistent only and is reported `OK-UNANCHORED` (asserted, not
  hidden).
- **10/10** field-level tamps (payload digest, stored head, actor, action
  kind, verdict, timestamp, seq, locus, first record, last record) each fail
  `verify` at the exact index with `FaultKind::StoredHead`.
- Negative controls: a forged verdict (refusal rewritten as acceptance, head
  left alone) fails at the exact record; a fully consistent rewrite of all
  forged verdicts passes only WITHOUT the anchor and fails `End { FinalHead }`
  WITH it; truncation and extension fail `End { Count }`.

**Kill criterion status: NOT triggered.** `verify()` localizes every
single-byte tamper to the exact record index (4336/4336 flips), and two
replays of the same events are byte-identical (roots, exported bytes, and
rendered text all equal).

## Gates

| Gate | Result |
|---|---|
| `cargo test` (stable 1.99.1) | 29/29 passed |
| `cargo +1.70.0 test` (lock moved aside, restored byte-identical) | 29/29 passed |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `#![forbid(unsafe_code)]` | set |
| MSRV 1.70 (`rust-version`) | declared + tested |
| third-party deps | none (honest-core + weight-journal by version only) |
| publish | false |

## Assumptions

- `verdict-log` cannot be a stage-1 dependency without breaking the MSRV 1.70
  gate (0.1.4 is edition 2024 / MSRV 1.85); the run/v1 shape is documented
  instead, per weight-journal's precedent.
- Actor and action-kind labels are `&'static str` in stage 1; owned-string
  support is a stage-2 concern.
- `Ledger::to_bytes` exports for comparison/pinning; decoding and persistence
  are deliberately out of stage-1 scope.
- The root is the chain head recorded at write time; tamper detection is
  `verify`'s job (same model as weight-journal's stored head).

## What stage 2 needs

1. **Decoding + persistence**: `Ledger::from_bytes` (reject bad magic/version,
   trailing bytes, invalid rows, broken chains at the exact index) so ledgers
   can be stored and re-verified from disk.
2. **The verdict-log/run/v1 emitter** (JSON by hand, no serde) per
   `docs/verdict-log-mapping.md`, once the MSRV question for `verdict-log` is
   settled (or stay dependency-free like weight-journal's adapter).
3. **Owned-string actors/actions** (`Cow<'static, str>` or side-table ids) for
   runtime-built events.
4. **Anchor distribution story**: how the genesis sha + count + head travel
   out of band (file, sidecar, or a parent ledger) so third parties can verify.
5. **Ordering policy**: decide whether non-decreasing `Hlc` words are enforced
   at push (stage 1 does not enforce; replay is order-faithful regardless).
6. **Merge/concurrency** if multiple producers write one ledger (weight-journal
   has a join-semilattice merge precedent to compose with).

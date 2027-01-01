# PRE-REGISTRATION — receipt-ledger 0.2.0

Frozen before the first 0.2.0 test run. Kill thresholds in this file are not
re-tuned after measurement. Existing 0.1.0 kills are not re-tuned and the
existing test files `tests/tamper.rs`, `tests/golden.rs`, `tests/negative.rs`,
and `tests/replay.rs` are not edited.

## Scope

0.2.0 adds, without changing the published `&'static str` field types, the
`Receipt::new` constructor, `PushError` variants, `VerifyFault` variants,
wire magic `RLDG`, encoding version `1`, receipt tag `RCPT1`, or the golden
root and rendering:

- `Ledger::from_bytes` strict decode of the 0.1.0 export image;
- an owned-string path that interns runtime labels into the published
  `&'static str` fields;
- an optional push-time HLC ordering check, OFF by default;
- an anchor sidecar carrying genesis sha256, record count, and head;
- `LICENSE-MIT` and `LICENSE-APACHE`.

`PushError` stays a two-variant enum. `origin-receipt` 0.1.0 matches it
exhaustively, so the HLC refusal is a new error type on a new method, not a
new `PushError` variant. `Ledger::push` keeps its 0.1.0 signature and, while
the check is OFF, its 0.1.0 behaviour.

Verdict-log emission, merge/concurrency, and third-party crates stay out of
scope. This file does not claim them.

## Frozen fixture

The existing stage-1 seed ledger: six receipts over the default genesis
`receipt-ledger/v1/genesis`, the same events as `tests/common/mod.rs`.

- golden root `6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432`
- genesis sha256 `f1c6f6a78691696ab7bf56cac9d3bbc8a2b631bce50a44eae4752c66fbaa8974`

The consistent-rewrite fixture flips the verdict of seed records 0, 1, and 3
to `Accept` and rebuilds the chain, matching the existing negative control.

Decode of a default-genesis image uses `Ledger::from_bytes`. Genesis bytes
are not in the 0.1.0 image; a caller-declared genesis uses
`Ledger::from_bytes_with_genesis`.

## Kill criteria

### K-decode — truncated, padded, or bit-flipped images fail decode

Fixture: the seed ledger exported with `Ledger::to_bytes`.

Planted flips, all required:

1. Exhaustive single-bit campaign: every bit of the clean image is flipped
   once, then restored. Planted count = `8 * image.len()`. A flip is caught
   when `Ledger::from_bytes` returns `Err`.
2. Seeded campaign, seed `0x51ED1ED6E12C0FFE`. A xorshift64 generator, started
   from that seed, chooses one bit in each byte of the clean image
   (`bit = state % 8` after one xorshift step per byte). Planted count =
   `image.len()`. A flip is caught when `Ledger::from_bytes` returns `Err`.
3. Truncation: the clean image with its last byte removed. Caught when
   decode returns `Err`. Count `1/1`.
4. Padding: the clean image with one trailing `0x00` byte. Caught when
   decode returns `Err`. Count `1/1`.

Exact index, required in addition to being caught:

- For every single-bit flip confined to record `i`'s row bytes or record
  `i`'s stored head, the decode error names index `i`.
- The record-local planted count is the sum over the six records of
  `8 * (row_len + 32)`.

Header bits, the count field, the header root, and each record's `row_len`
must fail decode. They are not required to name a record index, because the
corruption is not inside a record body.

- Kill HOLDS if exhaustive caught/planted equals planted/planted, seeded
  caught/planted equals planted/planted, truncation is `1/1`, padding is
  `1/1`, and every record-local flip names its exact index
  (named/planted equals planted/planted).
- Kill FIRES if any planted flip, truncation, or padding decodes
  successfully, or if any record-local flip is reported at a different
  index or with no index.
- The threshold is not lowered. The campaign prints caught/planted beside
  the existing encode-path number `4336/4336`.

### K-anchor — a consistently rewritten image fails with the anchor

Fixture: export the consistent-rewrite ledger described above.

- `Ledger::from_bytes` of that image succeeds. The rewrite is internally
  consistent. Count `1/1`.
- `verify(Some(&original_anchor))` on the decoded ledger fails. Count `1/1`.
- `verify(None)` on the decoded ledger returns `Outcome::Unanchored` and is
  reported as `OK-UNANCHORED`, never as a plain OK. Count `1/1`.

- Kill HOLDS if all three counts hold.
- Kill FIRES if the rewritten image fails to decode, if anchored verify
  succeeds, or if the unanchored result is reported as anchored OK.
- The threshold is not lowered.

### K-legacy — existing 0.1.0 kills still hold

The existing encode-path campaign, genesis campaign, field tamps, and
consistent-rewrite negative control are re-run unchanged.

- Kill HOLDS if the encode-path campaign still prints `4336/4336`, genesis
  flips still print `200/200`, and the existing negative control still
  fails `End { FinalHead }` with the anchor and returns `Unanchored`
  without it.
- Existing kill tests are not edited and not re-tuned.
- Kill FIRES if any of those existing assertions fail.

## Additional holds (frozen; not re-tuned)

- Byte-identical roundtrip: `from_bytes(to_bytes(seed))` re-encodes to the
  same bytes and the same golden root. Count `1/1`.
- Bad magic, bad version, and a short header are refused. Counts `1/1`
  each.
- An owned actor and action built at runtime survive push, export, and
  decode, and the decoded `actor` / `action_kind` strings equal the inputs.
  Count `1/1`.
- The published `Receipt::new(&'static str, &'static str, ...)` path still
  compiles. Count `1/1` (the existing golden suite).
- With the HLC check left OFF, a receipt whose HLC word is strictly less
  than the previous receipt's is accepted by `push`. Count `1/1`.
- With the HLC check turned ON, that same decreasing receipt is refused by
  the ordered push and the ledger length is unchanged. Count `1/1`.
- Anchor sidecar roundtrip of the seed anchor reproduces genesis sha256,
  count, and head. Count `1/1`. A sidecar with one trailing byte is
  refused. Count `1/1`.

## What this registration does not claim

- No change to the golden root, the golden rendering, or the 0.1.0 wire
  bytes of the seed ledger.
- No HLC enforcement on the default `push` path.
- No verdict-log emitter.
- No merge of concurrent ledgers.
- No crates.io publish.
- Interned runtime labels live for the process lifetime so the published
  `&'static str` fields remain valid. That lifetime is a disclosed limit,
  not a claim of a freeing allocator.

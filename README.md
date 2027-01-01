# receipt-ledger

A provable, human-readable audit ledger for automated actions.

When software acts on its own — reads a sensor, decides a route, stores a
result, refuses an instruction — most systems leave a log nobody can trust:
observability tools record what happened, but a log only *says* what happened.
It cannot prove it. `receipt-ledger` turns each action into a receipt that is

1. **hash-chained** — every receipt is linked to the one before it by
   SHA-256, so changing any record changes the chain's root;
2. **tamper-evident, with first-bad-record localization** — verification
   replays the chain and names the *exact index* of the first bad record,
   including for a single flipped byte;
3. **human-readable** — each receipt renders as a plain-language audit line a
   non-specialist can read:

   ```text
   #1 scout did store-cache: refused (REFUSE-BUDGET; cert budget/headroom 512/1); at logical-time 1700000000000:1; payload digest 4e07…; chain head 9a2c…
   ```

4. **replayable** — the chain can be re-derived from the event sequence, and
   replay is asserted byte-identical against the original;
5. **persistable** — `Ledger::from_bytes` reads the exported image back and
   refuses a truncated, padded, or altered image, naming the exact record
   when a row or a stored head is bad.

## A receipt

Each receipt carries: the **actor** (who acted), the **action kind** (what was
done), the **payload digest** (SHA-256 of the action's payload), the
**verdict** that came with it (accepted / refused with a closed refusal
vocabulary / inconclusive / could-not-look, from `honest-core`), a **logical
timestamp** (a weight-journal hybrid-logical-clock word), and an optional
**locus** (where it was measured, from `honest-core`).

The canonical encoding is deterministic: a version tag (`RCPT1`),
length-prefixed UTF-8 strings, little-endian integers, and no floats anywhere.
The same events always produce the same bytes, in debug and release alike.

## Verification

`verify` takes an optional **anchor** — the two trust roots read out of band:
the SHA-256 of the declared genesis bytes, and the record count with the final
head. With an anchor, every record is recomputed from its canonical bytes and
the first violation is reported at its exact record index; a consistent
rewrite of the whole log fails at the end. Without an anchor, only internal
consistency can be checked, and the result says so (`OK-UNANCHORED`), never a
plain OK. This is the same discipline the family's other audit crates use; the
chain itself is `honest-core`'s domain-separated SHA-256 chain, and this crate
composes it rather than reimplementing it.

## Example

```rust
use receipt_ledger::{payload_sha256, Hlc, Ledger, Receipt, Verdict, WhereMeasured};

let mut ledger = Ledger::new();
let ts = Hlc::new(1_700_000_000_000, 0).unwrap().0;
ledger
    .push(Receipt::new(
        "scout",
        "read-sensor",
        payload_sha256(b"sensor-frame-0"),
        Verdict::Accept,
        ts,
        Some(WhereMeasured::channel_only(2)),
    ))
    .unwrap();

let anchor = ledger.anchor(); // publish this out of band
assert!(ledger.verify(Some(&anchor)).is_ok());

// persist, then read the image and the anchor sidecar back
let image = ledger.to_bytes();
let decoded = receipt_ledger::Ledger::from_bytes(&image).unwrap();
assert_eq!(decoded.to_bytes(), image);
let sidecar = receipt_ledger::anchor_to_bytes(&anchor);
let restored = receipt_ledger::anchor_from_bytes(&sidecar).unwrap();
assert!(decoded.verify(Some(&restored)).is_ok());

print!("{}", ledger.to_text());
```

A label built at runtime uses `Receipt::from_owned`. The published
`Receipt::new` path, and the `&'static str` fields, stay as they were.
Runtime labels are interned for the life of the process.

## Honest limits

- Without an anchor, a fully consistent rewrite of the whole ledger also
  passes — that is what `OK-UNANCHORED` means, and it is reported as such.
  Decode of that rewritten image succeeds; only the out-of-band anchor
  refuses it.
- The export image does not carry the genesis bytes. `from_bytes` assumes
  the default genesis; any other genesis is passed to
  `from_bytes_with_genesis`.
- `Receipt::actor` and `Receipt::action_kind` remain `&'static str`.
  Runtime labels are interned and kept for the life of the process.
- The optional HLC order check is OFF by default. `Ledger::push` does not
  apply it. `Ledger::push_with_order` applies it only after
  `set_hlc_order_check(true)`.
- A ledger can be rendered as a `verdict-log/run/v1` stream. The first
  line is the ledger. Each later line is one receipt. The emitter does
  not depend on the `verdict-log` crate, whose current MSRV is above this
  crate's. Without an anchor the run is `no_verdict` and the diagnostic
  says `OK-UNANCHORED`. An empty ledger is status `not_run`. A tampered
  record is named at its exact index. Merge of concurrent ledgers is not
  part of this stage.
- The optional cargo feature `sig` signs that stream. The signature is a
  sidecar, not a field in the JSONL. With the feature off, the stream is
  the same unsigned record as before. A signature shows that a key holder
  produced those exact bytes. It does not turn an unanchored check into
  an anchored one.

```rust
use receipt_ledger::{payload_sha256, Hlc, Ledger, Receipt, Verdict};

let mut ledger = Ledger::new();
let ts = Hlc::new(1_700_000_000_000, 0).unwrap().0;
ledger
    .push(Receipt::new(
        "scout",
        "read-sensor",
        payload_sha256(b"sensor-frame-0"),
        Verdict::Accept,
        ts,
        None,
    ))
    .unwrap();
let anchor = ledger.anchor();
let anchored = ledger.verdict_log_stream(Some(&anchor));
assert!(anchored.contains("\"status\":\"pass\""));
let unanchored = ledger.verdict_log_stream(None);
assert!(unanchored.contains("OK-UNANCHORED"));
assert!(!unanchored.lines().next().unwrap().contains("\"status\":\"pass\""));
assert!(!anchored.contains("payloadType"));
assert!(!anchored.contains("\"signatures\""));
```

## Building

Stable Rust; MSRV 1.70 for the default build. Dependencies: `honest-core`
and `weight-journal` (both from this family, pinned by version). The
optional `sig` feature composes `determinism-cert` 0.2.0 and needs Rust
1.75. No third-party crates. Tests: `cargo test`; the tamper and replay
suites are the soundness gates. Sign with `cargo test --features sig`.

License: MIT OR Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE`.

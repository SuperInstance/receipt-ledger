# PRE-REGISTRATION — receipt-ledger 0.2.3

Frozen: 2027-01-01T05:08:58Z, before any crate test of this 0.2.3 battery
ran, and before the optional signature feature was implemented.

The 0.2.0 kill text in `PRE-REGISTRATION.md` stays frozen. The 0.2.1 kill
text in `PRE-REGISTRATION-0.2.1.md` stays frozen and is not edited. The
0.2.2 kill text in `PRE-REGISTRATION-0.2.2.md` stays frozen and is not
edited. This file is a new registration. It is not re-tuned after the
first measurement.

Two-number law: every rate prints its denominator.

## Scope frozen here

0.2.3 is additive. The default feature set stays the 0.2.2 emitter.
An optional cargo feature `sig` signs the emitted verdict-log stream and
adds a verify entry point. The signature travels as a sidecar DSSE
envelope. It is not a field and not an extra line in the default JSONL.

The `sig` feature composes published determinism-cert 0.2.0 with its
`sig` feature. It uses `envelope::sign_envelope` and
`envelope::authenticate_with_key`. It does not call `cert::issue` and
does not call `envelope::open_envelope`. Those two entry points require a
determinism-cert predicate or an in-toto Statement. A verdict-log JSONL
stream is neither. `sign_envelope` and `authenticate_with_key` sign and
check the DSSE PAE over the payload bytes stored in the envelope.

The sidecar payload is the exact emitted stream bytes. The payloadType is
`application/vnd.receipt-ledger.verdict-log-stream`. Verify requires both:

1. `authenticate_with_key` returns `verified` under the trusted public key.
2. The presented stream bytes equal the decoded sidecar payload.

A valid signature over a different payload does not authenticate a
tampered presented stream.

With the feature OFF, `Ledger::verdict_log_stream` emits the same JSONL
shape as 0.2.2. The crate version bump changes `tool_version` from
`0.2.2` to `0.2.3`, because `tool_version` is `CARGO_PKG_VERSION`. That
field already changed on the 0.2.1 and 0.2.2 bumps. Raw digest equality
with a 0.2.2 stream is therefore impossible after the required version
bump. The frozen identity rule is: after rewriting every
`"tool_version":"0.2.3"` to `"tool_version":"0.2.2"`, the default stream
is byte-identical to the 0.2.2 stream for the same ledger and anchor.
No other field and no extra line may change.

Reference 0.2.2 stream sha256, measured from the landed 0.2.2 crate
before this freeze:

| stream | sha256 |
|---|---|
| seed anchored | `935418344a9962cf7a404fe09c6b3c8771a5fda2ddf715109f020e83c2244bf3` |
| seed unanchored | `c114528305d239729dca2c30b17918e369dc2a847a318eb59bf8d0b9485c26b0` |
| tamper at record 2 | `4d811a49816d2dc6dfbd0ad97a9eb71874397ba54fc913124ae1b1c350aa09c6` |
| rewrite with the original anchor | `094f719df0ba14562a36864d5d6ea177a2230bcd6f5eeca0518bcdc823e57895` |
| rewrite without an anchor | `42c3bce25a60e71f8f8397ea7e089ea3f36a6e2000f3b3c4aecc480d6a8f08e9` |
| empty ledger | `ca1300c4a0daee6d8d35bf1a57d68eea8c808bc7e0cea064030d82055c62d2dd` |

The 0.2.2 empty-ledger mapping stays status `not_run` with cause
`not_run`. RLDG v1 wire bytes and golden root
`6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432` stay
unchanged. Non-empty mappings stay:

| case | status | cause |
|---|---|---|
| non-empty, `verify(Some(anchor))` returns Anchored | `pass` | null |
| empty ledger | `not_run` | `not_run` |
| verify fault | `no_verdict` | `broken_input` |
| non-empty, `verify(None)` returns Unanchored | `no_verdict` | `unsupported_construct` |

An unanchored consistent ledger is never `pass`. Its diagnostic contains
`OK-UNANCHORED`. A signed unanchored stream is still not an anchored
verify.

Pins stay `honest-core =0.1.2` and `weight-journal =0.1.2`.
determinism-cert is pinned `=0.2.0`, optional, and enabled only by
feature `sig`. Default receipt-ledger MSRV stays 1.70. The `sig` feature
requires the MSRV of determinism-cert 0.2.0, which is 1.75; dyadic-exact
0.1.0, pulled by determinism-cert, declares 1.74. The sig-feature gate
is therefore rustc 1.75.

A signature authenticates the stream bytes under a key. It does not
prove that the ledger contents are true, and it does not turn an
unanchored verify into an anchored one.

## Suites

The original 0.2.0 suite must still pass 38/38 on default features:
13 unit, 9 decode, 4 golden, 4 tamper, 3 replay, 3 negative, 2 doctest.

The 0.2.2 suite must still pass 47/47 on default features: those 38 plus
8 vlog plants and 3 doctests.

The `sig` feature adds plants for a good signature, a forged signature, a
wrong key, and a tampered stream under a valid signature.

## External format check

Published verdict-log 0.1.4 and published verdict-log 0.1.5 are external
checkers, not dependencies. These six default-feature streams are
re-validated against both:

1. seed anchored
2. seed unanchored
3. tamper at record 2
4. consistent rewrite with the original anchor
5. consistent rewrite without an anchor
6. empty ledger

Each accepted stream must also re-parse through
`CheckRun::from_json_str` and `to_json` byte-identical. Target: 6/6
accepted on each checker.

## Kill

The kill fires if any of the following holds. Kill text is frozen before
the run.

1. The 0.2.0 suite does not re-fire 38/38 on default features, or a
   golden, wire byte, or existing public API changes.
2. The 0.2.2 suite does not re-fire 47/47 on default features.
3. A default-feature stream contains a signature field or an extra line,
   or after rewriting `tool_version` from `0.2.3` to `0.2.2` it is not
   byte-identical to the matching 0.2.2 reference stream.
4. Any of the six default streams is refused by published verdict-log
   0.1.4 or 0.1.5, or an accepted stream does not re-parse
   byte-identical.
5. The empty-ledger CheckRun is not status `not_run` with cause `not_run`.
6. Any 0.2.2 mapping other than the crate version field changes.
7. An unanchored consistent ledger, or a consistent rewrite, is emitted
   with run status `pass`.
8. A tampered record is not named at its exact index in the emitted log.
9. A forged signature or a wrong-key signature is accepted.
10. A tampered stream is accepted under a signature that verified for the
    original stream.
11. The default unsigned stream changes except for the frozen
    `tool_version` rewrite.
12. A rate is printed without its denominator.
13. This kill text or the expected-verdict table is edited after the first
    measurement.
14. `PRE-REGISTRATION-0.2.1.md` or `PRE-REGISTRATION-0.2.2.md` is edited.
15. The default-feature crate fails `cargo +1.70.0 test --locked`.

If the kill fires, the negative is the deliverable. The crate is not
retuned and re-scored under this preregistration.

## MSRV lock procedure

Declared default MSRV is 1.70. The default gate is
`cargo +1.70.0 test --locked`. The sig-feature gate is
`cargo +1.75.0 test --locked --features sig`. The lockfile is generated
with cargo 1.70 so the lock stays version 3.

## What this registration does not measure

- Merge of concurrent ledgers.
- Depending on the verdict-log crate.
- Key custody, rotation, or a transparency log.
- Genesis recovery from the image.
- Widening the honest-core pin past `=0.1.2`.
- Widening the weight-journal pin past `=0.1.2`.

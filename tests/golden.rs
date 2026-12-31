//! Golden-pinned chain root, rendering, and encoding determinism.

mod common;

use common::{seed_events, seed_ledger};
use receipt_ledger::{digest_hex, replay, Ledger, Outcome};

const GOLDEN_ROOT: &str = "6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432";

const GOLDEN_TEXT: &str = r#"receipt-ledger audit trail
genesis: sha256 f1c6f6a78691696ab7bf56cac9d3bbc8a2b631bce50a44eae4752c66fbaa8974
#0 scout did read-sensor: accepted; at logical-time 1700000000000:0; payload digest e24decdeb5d56a96e8fd1bc68adfc3ffedfdc6de36b70100edaafe9996159322; chain head de927cc96ccc4409ae5003537658e4023ac518d2f33f5fbb2a9596a17dc1c031; locus channel=2
#1 scout did store-cache: refused (REFUSE-BUDGET; cert budget/headroom 512/1); at logical-time 1700000000000:1; payload digest 626ddfc63c04619f91ba929bdd02346d33eb0ea3dbc5db472c667b22ab352044; chain head fe8c90645c6171399a9278e1f1ac8f9745e3ef5a96822b159e270feb02a7944e
#2 planner did decide-route: accepted; at logical-time 1700000000000:2; payload digest e6105ececb6e7587a796bf56e39f68f7eee970278bfdbf863b7ea96557e4bdfa; chain head 68f5420664c8f6b5fc09c0b88ca411b9680e6a8c845c3b0965ef862eb727eb3e; locus channel=1 frame=9
#3 planner did announce: refused (REFUSE-RUNG); at logical-time 1700000000000:3; payload digest bb327b117b59c59c61ef79a5d1b1e1f2c7a393366b9807675be1f3ab50cf5126; chain head f257434950a79d9534f3b54be9e9593c6fb932c92016183a37581718e7a6aeb1
#4 auditor did audit-summary: inconclusive; at logical-time 1700000000000:4; payload digest ba0beab7b0821d9dcb6c7d59fafc26145748f4ddcd5ac82e136eb2b8689096d0; chain head dc90450dabe1db75f2c17320111d0dcba145bed17fbdd073160844ac2f9adbae; locus whole
#5 auditor did report: could not look; at logical-time 1700000000000:5; payload digest fd23958abbba337156c6cb2529e209265874cb4f43d5092efc6ba7e04f9a6228; chain head 6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432
root 6a05237014d098f570e73a7f04bb56929174d1f68bbd4aba64512465cf78f432 (6 records)
"#;

#[test]
fn golden_chain_root() {
    let ledger = seed_ledger();
    assert_eq!(digest_hex(&ledger.root()), GOLDEN_ROOT);
    let anchor = ledger.anchor();
    assert_eq!(anchor.records, 6);
    assert_eq!(
        ledger.verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 6 })
    );
}

#[test]
fn golden_rendering() {
    assert_eq!(seed_ledger().to_text(), GOLDEN_TEXT);
}

#[test]
fn replay_reaches_the_same_root() {
    let ledger = seed_ledger();
    let rebuilt = replay(receipt_ledger::DEFAULT_GENESIS, &seed_events());
    assert_eq!(rebuilt.root(), ledger.root());
    assert_eq!(rebuilt.to_bytes(), ledger.to_bytes());
}

#[test]
fn encoding_is_deterministic_and_seq_is_ledger_assigned() {
    let r = seed_events()[0];
    assert_eq!(r.encode_vec(), r.encode_vec());
    let mut ledger = Ledger::new();
    ledger.push(r).unwrap();
    assert_eq!(ledger.get(0).unwrap().receipt.seq, 0);
    ledger.push(seed_events()[1]).unwrap();
    assert_eq!(ledger.get(1).unwrap().receipt.seq, 1);
    // a hand-set seq on the input is ignored: the ledger assigns positions
    let mut smuggled = seed_events()[2];
    smuggled.seq = 999;
    ledger.push(smuggled).unwrap();
    assert_eq!(ledger.get(2).unwrap().receipt.seq, 2);
}

//! Tamper tests: every single-bit flip of a record must be named at its
//! exact index, and the pre-registered kill criterion is checked here.

mod common;

use common::{seed_events, seed_ledger};
use honest_core::{flip_campaign, FaultKind, Verifier};
use receipt_ledger::{
    Ledger, Outcome, Receipt, Verdict, VerifyFault, WhereMeasured, DEFAULT_GENESIS, DOMAIN,
};

/// Every bit of every record's canonical row: the flip must be reported at
/// the exact record that holds it.
#[test]
fn every_bit_flip_of_a_record_is_named_at_its_exact_index() {
    let ledger = seed_ledger();
    let anchor = ledger.anchor();
    let genesis = ledger.genesis().to_vec();
    let mut total = 0u64;
    for i in 0..ledger.len() {
        let mut row = ledger.get(i).unwrap().receipt.encode_vec();
        let stored_head = ledger.get(i).unwrap().head;
        let prefix: Vec<Receipt> = (0..i).map(|j| ledger.get(j).unwrap().receipt).collect();
        let bits = 0..row.len() * 8;
        let runs = flip_campaign(
            &mut row,
            bits,
            |buf| {
                let mut v = Verifier::new(DOMAIN, &genesis, Some(&anchor)).map_err(|f| f.seq)?;
                for r in &prefix {
                    v.push(r, None, true).map_err(|f| f.seq)?;
                }
                v.push(buf, Some(&stored_head), true).map_err(|f| f.seq)?;
                Ok(())
            },
            |_| (i + 1) as u64,
        )
        .unwrap_or_else(|m| {
            panic!(
                "KILL: record {} bit {}: expected seq {}, reported {:?}",
                i, m.bit, m.expected_seq, m.reported
            )
        });
        assert_eq!(runs, row.len() as u64 * 8);
        println!(
            "[tamper] record {}: {} row bytes ({} bit flips), all localized to the exact index",
            i,
            row.len(),
            runs
        );
        total += runs;
    }
    assert!(total > 0);
    println!(
        "[tamper] bit flips run, all localized to the exact record: {}",
        total
    );
}

/// Field-level tampering through the ledger's own storage: each must fail at
/// the exact index.
#[test]
fn field_tamper_is_named_at_exact_index() {
    type Mutation = fn(&mut Ledger);
    let cases: Vec<(&str, usize, Mutation)> = vec![
        ("payload digest", 2, |l| {
            l.get_mut(2).unwrap().receipt.payload_digest[7] ^= 0xff;
        }),
        ("stored head", 2, |l| {
            l.get_mut(2).unwrap().head[0] ^= 0x01;
        }),
        ("actor", 2, |l| {
            l.get_mut(2).unwrap().receipt.actor = "forger";
        }),
        ("action kind", 2, |l| {
            l.get_mut(2).unwrap().receipt.action_kind = "erase-everything";
        }),
        ("verdict", 3, |l| {
            l.get_mut(3).unwrap().receipt.verdict = Verdict::Accept;
        }),
        ("timestamp", 2, |l| {
            l.get_mut(2).unwrap().receipt.timestamp_logical ^= 1;
        }),
        ("seq", 2, |l| {
            l.get_mut(2).unwrap().receipt.seq = 99;
        }),
        ("locus", 2, |l| {
            l.get_mut(2).unwrap().receipt.locus = Some(WhereMeasured::frame_only(42));
        }),
        ("first record", 0, |l| {
            l.get_mut(0).unwrap().receipt.payload_digest[0] ^= 0x01;
        }),
        ("last record", 5, |l| {
            l.get_mut(5).unwrap().receipt.payload_digest[31] ^= 0x80;
        }),
    ];
    for (name, expected, mutate) in cases {
        let mut ledger = seed_ledger();
        let anchor = ledger.anchor();
        mutate(&mut ledger);
        match ledger.verify(Some(&anchor)) {
            Err(VerifyFault::Record { index, kind }) => {
                assert_eq!(kind, FaultKind::StoredHead);
                assert_eq!(index, expected, "tampered {}: index {}", name, index);
            }
            other => panic!("tampered {}: expected Record fault, got {:?}", name, other),
        }
    }
}

/// Genesis tampering: with the anchor read out of band, every flip is caught
/// at seq 0. Without the anchor, the honest boundary: only internal
/// consistency remains, reported as such.
#[test]
fn genesis_flips_fail_at_seq_zero_with_anchor() {
    let ledger = seed_ledger();
    let anchor = ledger.anchor();
    let events = seed_events();
    let mut total = 0u64;
    for bit in 0..DEFAULT_GENESIS.len() * 8 {
        let mut g = DEFAULT_GENESIS.to_vec();
        g[bit / 8] ^= 1u8 << (bit % 8);
        let mut l2 = Ledger::with_genesis(&g);
        for e in &events {
            l2.push(*e).unwrap();
        }
        assert!(
            matches!(l2.verify(Some(&anchor)), Err(VerifyFault::Genesis)),
            "genesis bit {} escaped",
            bit
        );
        total += 1;
    }
    assert_eq!(total, DEFAULT_GENESIS.len() as u64 * 8);
    println!("[tamper] genesis bit flips caught at seq 0: {}", total);

    // The honest boundary, asserted rather than hidden: without the anchor a
    // rewritten genesis is internally consistent only.
    let mut g = DEFAULT_GENESIS.to_vec();
    g[0] ^= 0xff;
    let mut l3 = Ledger::with_genesis(&g);
    for e in &events {
        l3.push(*e).unwrap();
    }
    assert!(matches!(
        l3.verify(None),
        Ok(Outcome::Unanchored { records: 6 })
    ));
    println!("[tamper] unanchored rewritten genesis: reported OK-UNANCHORED, as documented");
}

/// Tampering shows up in the exported image and fails verification at the
/// exact index. (The root is the chain head recorded at write time; tamper
/// detection is `verify`'s job, exactly as in the family's journals.)
#[test]
fn tamper_changes_the_exported_image_and_fails_verify() {
    let ledger = seed_ledger();
    let clean = ledger.to_bytes();
    let mut l2 = seed_ledger();
    l2.get_mut(4).unwrap().receipt.timestamp_logical ^= 1;
    assert_ne!(l2.to_bytes(), clean);
    let anchor = ledger.anchor();
    assert!(matches!(
        l2.verify(Some(&anchor)),
        Err(VerifyFault::Record { index: 4, .. })
    ));
}

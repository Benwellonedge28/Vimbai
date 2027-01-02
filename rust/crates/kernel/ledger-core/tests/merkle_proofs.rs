//! Merkle proofs across the public face: a proof speaks only for its own leaf and root, and no proof format is accepted until one is
//! approved.

#![forbid(unsafe_code)]

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::integrity::merkle::construction::root_of;
use vimbai_ledger_core::integrity::merkle::verification::{inclusion_path, verify_inclusion};
use vimbai_ledger_core::integrity::proofs::inclusion::{check_inclusion, InclusionProof};

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

#[test]
fn a_path_proves_its_own_leaf_only_and_no_format_is_approved() {
    let data: Vec<&[u8]> = vec![b"a", b"b", b"c"];
    let root = root_of(&data, &mut budget()).expect("a root");
    let path = inclusion_path(&data, 1, &mut budget()).expect("a path");
    assert_eq!(verify_inclusion(1, 3, b"b", &path, &root), Ok(true));
    assert_eq!(verify_inclusion(1, 3, b"c", &path, &root), Ok(false));
    let other = root_of(&[b"x", b"y", b"z"], &mut budget()).expect("a root");
    assert_eq!(verify_inclusion(1, 3, b"b", &path, &other), Ok(false));
    let proof = InclusionProof {
        version: 1,
        index: 1,
        size: 3,
        path,
    };
    let mut leaf = [0u8; 32];
    leaf[0] = b'b';
    assert!(check_inclusion(&proof, &leaf, &root).is_err());
}

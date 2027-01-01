//! Recovery across the public face: the last verified state is the latest complete cut, a restore with the same number of records but
//! changed links does not activate, and the vectors' cases all hold.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use serde_json::Value;
use vimbai_ledger_core::persistence_contracts::migration_requirements::{compare_stores, Copied};
use vimbai_ledger_core::recovery_contracts::activation_verification::{activation, Activation};
use vimbai_ledger_core::recovery_contracts::last_verified_state::{last_verified, Cut};
use vimbai_ledger_core::recovery_contracts::restoration_requirements::Restoration;

#[test]
fn every_recovery_cut_case_gives_the_hand_worked_answer() {
    let held: Value = serde_json::from_str(include_str!("../test_vectors/recovery/vectors.json"))
        .expect("the vectors read");
    for one in held["vectors"].as_array().expect("a list") {
        let cuts: Vec<Cut> = one["cuts"]
            .as_array()
            .expect("cuts")
            .iter()
            .map(|cut| Cut {
                at: cut[0].as_u64().expect("a place"),
                complete: cut[1].as_bool().expect("complete or not"),
            })
            .collect();
        let result = last_verified(&cuts);
        assert_eq!(result.verified, one["verified"].as_u64(), "{}", one["id"]);
        let later: Vec<u64> = one["later_incomplete"]
            .as_array()
            .expect("a list")
            .iter()
            .map(|v| v.as_u64().expect("a place"))
            .collect();
        assert_eq!(result.later_incomplete, later, "{}", one["id"]);
    }
}

#[test]
fn the_same_row_count_with_changed_links_does_not_activate() {
    let source = BTreeMap::from([(
        "r1".to_owned(),
        Copied {
            amount: "5".into(),
            parent: Some("p1".into()),
        },
    )]);
    let restored = BTreeMap::from([(
        "r1".to_owned(),
        Copied {
            amount: "5".into(),
            parent: Some("p2".into()),
        },
    )]);
    let mismatches = compare_stores(&source, &restored);
    assert_eq!(source.len(), restored.len());
    assert!(!mismatches.is_empty());
    let restore = Restoration {
        readable: true,
        complete: true,
        equivalent: mismatches.is_empty(),
        approved_to_serve: true,
    };
    assert_eq!(activation(&restore, true), Activation::RestoreNotQualified);
}

//! Posting across the public face: validation writes nothing, a plan is committed only when the store's read-back matches it, and a lost
//! receipt leaves the outcome unknown.

#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;

use support::checkpoints::budget;
use support::fixtures::{sale, scope};
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::posting::commitment_plan::prepare;
use vimbai_ledger_core::posting::postconditions::{committed, ReadBack};
use vimbai_ledger_core::posting::validated_intent::{validate_posting, PostingOutcome};
use vimbai_ledger_core::transaction::idempotency::receipt_binding::{what_is_known, Known};

#[test]
fn a_plan_is_committed_only_by_a_matching_read_back() {
    let start = genesis(&scope("b"), &mut budget()).expect("a genesis");
    let outcome = validate_posting(
        &scope("b"),
        sale("b", "e1", "op-1", "10"),
        &[],
        start,
        &mut budget(),
    )
    .expect("valid");
    let PostingOutcome::Post(validated) = outcome else {
        panic!("not posted")
    };
    let plan = prepare(&validated, BTreeMap::new(), &mut budget()).expect("a plan");
    assert!(!committed(&plan, None));
    assert_eq!(what_is_known(None, "op-1", plan.payload()), Known::Unknown);
    let back = ReadBack {
        operation: "op-1".into(),
        sequence: 1,
        commitment: *plan.commitment(),
    };
    assert!(committed(&plan, Some(&back)));
}

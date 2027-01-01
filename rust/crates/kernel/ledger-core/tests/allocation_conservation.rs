//! Allocation across the public face: ten split into 3.33 and 6.66 leaves 0.01, which must be stated; leaving it out is refused.

#![forbid(unsafe_code)]

mod support;

use support::amounts::money;
use vimbai_ledger_core::monetary::allocation::allocation_evidence::AllocationEvidence;
use vimbai_ledger_core::monetary::allocation::verification::verify_allocation;

#[test]
fn the_residual_of_a_split_is_kept_and_not_silently_dropped() {
    let split = AllocationEvidence::new(
        money("10"),
        vec![money("3.33"), money("6.66")],
        money("0.01"),
        1,
    )
    .expect("the parts and residual make ten");
    assert_eq!(split.parts, vec![money("3.33"), money("6.66")]);
    assert_eq!(split.residual, money("0.01"));
    assert!(verify_allocation(&money("10"), &split).is_ok());
    assert!(AllocationEvidence::new(
        money("10"),
        vec![money("3.33"), money("6.66")],
        money("0"),
        1
    )
    .is_err());
}

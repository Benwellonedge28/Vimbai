//! Repeats across the public face: an operation sent twice after its answer was lost leaves one entry, and the same operation with other
//! content is refused.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::sale;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::transaction::idempotency::duplicate_equivalence::{admit, Admission};

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

#[test]
fn a_lost_answer_sent_again_is_one_entry_and_changed_content_is_refused() {
    let first = sale("b", "e1", "op-1", "10");
    let held = vec![first.clone()];
    let again = sale("b", "e1", "op-1", "10");
    assert!(matches!(
        admit(&held, &again, &mut budget()),
        Ok(Admission::Repeat(_))
    ));
    let changed = sale("b", "e1", "op-1", "11");
    assert!(admit(&held, &changed, &mut budget()).is_err());
}

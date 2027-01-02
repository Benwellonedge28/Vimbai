//! Running out of budget across the public face: checks that did not run say so, nothing is passed, and what did run is the same each
//! time.

#![forbid(unsafe_code)]

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::foundation::errors::LedgerError;
use vimbai_ledger_core::resource_management::validation_cost::{
    all_passed, run_mandatory, CheckOutcome, MandatoryCheck,
};

fn run(limit: u64) -> Vec<(&'static str, CheckOutcome)> {
    let pass = || Ok::<(), LedgerError>(());
    let cost = WorkCost {
        work: 10,
        bytes: 10,
    };
    let checks: [MandatoryCheck<'_>; 3] = [
        ("balance", cost, &pass),
        ("scope", cost, &pass),
        ("chain", cost, &pass),
    ];
    run_mandatory(
        &checks,
        &mut WorkBudget::new(WorkCost {
            work: limit,
            bytes: limit,
        }),
    )
}

#[test]
fn a_budget_that_stops_early_passes_nothing_and_stops_the_same_way_each_time() {
    let short = run(20);
    assert_eq!(short.last().unwrap().1, CheckOutcome::NotRun);
    assert!(!all_passed(&short));
    assert_eq!(short, run(20));
    assert!(all_passed(&run(30)));
}

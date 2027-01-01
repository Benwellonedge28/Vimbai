//! Accounting across the public face: an entry checked under one policy edition is not taken as checked under a later one.

#![forbid(unsafe_code)]

mod support;

use support::policies::{EDITION_A, EDITION_B};
use vimbai_ledger_core::accounting_constraints::verification::{recheck, Recheck};
use vimbai_ledger_core::foundation::versions::StateEdition;

#[test]
fn a_check_under_edition_a_is_not_run_when_only_edition_b_is_held() {
    let a = StateEdition(u64::from(EDITION_A.edition));
    let b = StateEdition(u64::from(EDITION_B.edition));
    assert_eq!(recheck(a, &[b], || Ok(())), Recheck::NotRun { recorded: a });
    assert_eq!(recheck(a, &[a, b], || Ok(())), Recheck::Passed);
}

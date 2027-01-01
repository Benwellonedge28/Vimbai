//! Periods across the public face: a period closed between preparing an entry and committing it stops the entry, and the entry keeps its
//! date.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::{sale, scope};
use vimbai_common::temporal::CivilDate;
use vimbai_ledger_core::foundation::versions::StateEdition;
use vimbai_ledger_core::period_constraints::period_reference::PeriodRef;
use vimbai_ledger_core::period_constraints::period_snapshot::{PeriodSnapshot, PeriodState};
use vimbai_ledger_core::period_constraints::verification::verify_at_commit;

fn january(state: PeriodState, edition: u64) -> PeriodSnapshot {
    let day = |d| CivilDate::new(2027, 1, d).expect("a day");
    PeriodSnapshot {
        period: PeriodRef::new(scope("b"), 1, "2027-01", day(1), day(31)).expect("a period"),
        state,
        edition: StateEdition(edition),
    }
}

#[test]
fn a_close_between_preparing_and_committing_stops_the_entry_and_keeps_its_date() {
    let entry = sale("b", "e1", "op-1", "10");
    let day = entry.effective.expect("a day");
    assert!(verify_at_commit(
        &january(PeriodState::Open, 3),
        &january(PeriodState::Open, 3),
        day
    )
    .is_ok());
    assert!(verify_at_commit(
        &january(PeriodState::Open, 3),
        &january(PeriodState::Closed, 4),
        day
    )
    .is_err());
    assert_eq!(entry.effective, Some(day));
}

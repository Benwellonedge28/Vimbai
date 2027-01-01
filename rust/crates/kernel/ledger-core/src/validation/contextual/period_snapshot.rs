//! The period a validation used: which period and at what edition, kept apart from the entry's own day. Validation reads the period; it
//! never opens or closes one.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::period_constraints::open_period::check_open;
use crate::period_constraints::period_snapshot::PeriodSnapshot;

pub fn check_period(snapshot: &PeriodSnapshot, effective: CivilDate) -> Result<(), LedgerError> {
    check_open(snapshot, effective)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period_constraints::period_snapshot::fixture::january;
    use crate::period_constraints::period_snapshot::PeriodState;

    #[test]
    fn an_entry_dated_in_a_closed_period_is_refused_and_nothing_is_reopened() {
        let day = CivilDate::new(2027, 1, 15).unwrap();
        assert!(check_period(&january(PeriodState::Open), day).is_ok());
        let closed = january(PeriodState::Closed);
        assert!(check_period(&closed, day).is_err());
        assert_eq!(closed.state, PeriodState::Closed);
    }
}

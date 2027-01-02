//! The entry's day must fall in the period snapshot it was checked against. A snapshot of another period says nothing about this entry,
//! and the check never opens or closes a period.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::period_constraints::period_snapshot::PeriodSnapshot;

pub fn day_in_snapshot(snapshot: &PeriodSnapshot, day: CivilDate) -> Result<(), LedgerError> {
    if snapshot.period.holds(day) {
        Ok(())
    } else {
        Err(LedgerError::IncomparableCut)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period_constraints::period_snapshot::fixture::january;
    use crate::period_constraints::period_snapshot::PeriodState;

    #[test]
    fn a_february_day_checked_against_january_is_refused() {
        let jan = january(PeriodState::Open);
        assert!(day_in_snapshot(&jan, CivilDate::new(2027, 1, 20).unwrap()).is_ok());
        assert!(day_in_snapshot(&jan, CivilDate::new(2027, 2, 1).unwrap()).is_err());
    }
}

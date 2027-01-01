//! An ordinary entry may go into a period only when the period holds its day and is open, as the period's owner says. Checking this
//! reserves nothing; the commit checks it again.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::period_constraints::period_snapshot::{PeriodSnapshot, PeriodState};

pub fn check_open(snapshot: &PeriodSnapshot, effective: CivilDate) -> Result<(), LedgerError> {
    if !snapshot.period.holds(effective) {
        return Err(LedgerError::Unreadable {
            what: "a day inside the period",
            said: effective.to_string(),
        });
    }
    if snapshot.state != PeriodState::Open {
        return Err(LedgerError::Unreadable {
            what: "an open period",
            said: snapshot.period.name.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period_constraints::period_snapshot::fixture::january;

    #[test]
    fn an_open_period_takes_its_own_days_only() {
        let day = |m, d| CivilDate::new(2027, m, d).unwrap();
        assert!(check_open(&january(PeriodState::Open), day(1, 15)).is_ok());
        assert!(check_open(&january(PeriodState::Open), day(2, 1)).is_err());
        assert!(check_open(&january(PeriodState::Closed), day(1, 15)).is_err());
    }
}

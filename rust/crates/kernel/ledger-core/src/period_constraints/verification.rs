//! At commit the period is read again. An open period seen when the entry was prepared does not prove it is open now: the period read
//! back must be the same edition and still open.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::period_constraints::open_period::check_open;
use crate::period_constraints::period_snapshot::PeriodSnapshot;

pub fn verify_at_commit(
    prepared_with: &PeriodSnapshot,
    read_back: &PeriodSnapshot,
    effective: CivilDate,
) -> Result<(), LedgerError> {
    prepared_with.still_current(read_back.edition)?;
    check_open(read_back, effective)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::versions::StateEdition;
    use crate::period_constraints::period_snapshot::fixture::january;
    use crate::period_constraints::period_snapshot::PeriodState;

    #[test]
    fn a_period_closed_since_the_entry_was_prepared_stops_it() {
        let day = CivilDate::new(2027, 1, 15).unwrap();
        let open = january(PeriodState::Open);
        assert!(verify_at_commit(&open, &open, day).is_ok());
        let mut closed = january(PeriodState::Closed);
        closed.edition = StateEdition(open.edition.0 + 1);
        assert!(verify_at_commit(&open, &closed, day).is_err());
    }
}

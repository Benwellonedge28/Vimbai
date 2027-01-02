//! Before a period's closing entries are checked: its owner has confirmed the inputs (such as the bank reconciled) and the period is
//! still at the edition those inputs were read at.

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;
use crate::period_constraints::period_snapshot::PeriodSnapshot;

pub fn check_ready_to_close(
    snapshot: &PeriodSnapshot,
    confirmed: &[(&str, bool)],
    now: StateEdition,
) -> Result<(), LedgerError> {
    if let Some((input, _)) = confirmed.iter().find(|(_, done)| !done) {
        return Err(LedgerError::UnknownOriginal {
            entry: (*input).to_owned(),
        });
    }
    snapshot.still_current(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period_constraints::period_snapshot::{fixture::january, PeriodState};

    #[test]
    fn closing_waits_for_every_confirmed_input_and_an_unchanged_period() {
        let open = january(PeriodState::Open);
        assert!(check_ready_to_close(&open, &[("bank reconciled", true)], StateEdition(3)).is_ok());
        assert!(
            check_ready_to_close(&open, &[("bank reconciled", false)], StateEdition(3)).is_err()
        );
        assert!(
            check_ready_to_close(&open, &[("bank reconciled", true)], StateEdition(4)).is_err()
        );
    }
}

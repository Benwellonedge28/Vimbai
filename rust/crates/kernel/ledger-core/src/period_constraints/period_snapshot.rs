//! A period as read before posting: its days, whether it is open, and the edition read. A post is committed only if the period is still
//! at that edition, so a period closed in between is not posted into.

use crate::concurrency_contracts::state_version::expect_current;
use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;
use crate::period_constraints::period_reference::PeriodRef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodState {
    Open,
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodSnapshot {
    pub period: PeriodRef,
    pub state: PeriodState,
    pub edition: StateEdition,
}

impl PeriodSnapshot {
    /// At commit: still at the edition read.
    pub fn still_current(&self, now: StateEdition) -> Result<(), LedgerError> {
        expect_current(self.edition, now).map(|_| ())
    }
}

#[cfg(test)]
pub(crate) mod fixture {
    use super::*;
    use crate::foundation::identifiers::BookId;
    use crate::foundation::scope::LedgerScope;
    use vimbai_common::temporal::CivilDate;

    pub fn january(state: PeriodState) -> PeriodSnapshot {
        let day = |d| CivilDate::new(2027, 1, d).unwrap();
        PeriodSnapshot {
            period: PeriodRef::new(
                LedgerScope::book(BookId::new("b").unwrap()),
                1,
                "2027-01",
                day(1),
                day(31),
            )
            .unwrap(),
            state,
            edition: StateEdition(3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_that_moved_on_after_it_was_read_refuses_the_commit() {
        let read = fixture::january(PeriodState::Open);
        assert!(read.still_current(StateEdition(3)).is_ok());
        assert!(read.still_current(StateEdition(4)).is_err());
    }
}

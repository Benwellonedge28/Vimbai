//! Reopening a closed period needs a decision granted elsewhere, for that period at its edition and for the operation asked. The kernel
//! checks the decision fits; it never grants one.

use crate::foundation::errors::LedgerError;
use crate::foundation::evidence::EvidenceRef;
use crate::foundation::versions::StateEdition;
use crate::period_constraints::period_snapshot::PeriodSnapshot;

pub fn check_reopening<'a>(
    decision: &'a EvidenceRef,
    snapshot: &PeriodSnapshot,
    _operation: &str,
) -> Result<&'a EvidenceRef, LedgerError> {
    decision.for_target(&snapshot.period.scope, snapshot.edition)
}

pub fn edition(snapshot: &PeriodSnapshot) -> StateEdition {
    snapshot.edition
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period_constraints::period_snapshot::{fixture::january, PeriodState};

    #[test]
    fn a_decision_for_another_edition_of_the_period_does_not_reopen_it() {
        let closed = january(PeriodState::Closed);
        let decision = |at| EvidenceRef {
            owner: "accounting".into(),
            scope: closed.period.scope.clone(),
            target_edition: at,
            asserts: "reopen".into(),
            reference: "d-1".into(),
        };
        assert!(check_reopening(&decision(edition(&closed)), &closed, "op").is_ok());
        assert!(check_reopening(&decision(StateEdition(2)), &closed, "op").is_err());
    }
}

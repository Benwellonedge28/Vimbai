//! What checking a piece of evidence costs, charged by its size before it is looked at. Running out leaves it unchecked; it never
//! lowers what the evidence must show.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceCheck {
    Checked,
    NotRun,
}

/// Charges for evidence of `size` bytes and runs `check` if it fits; otherwise the evidence stays unchecked.
pub fn check_within(
    size: u64,
    budget: &mut WorkBudget,
    check: impl FnOnce() -> Result<(), LedgerError>,
) -> Result<EvidenceCheck, LedgerError> {
    if budget
        .charge_passing(WorkCost {
            work: size,
            bytes: size,
        })
        .is_err()
    {
        return Ok(EvidenceCheck::NotRun);
    }
    check()?;
    Ok(EvidenceCheck::Checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_too_large_for_the_budget_is_left_unchecked_and_never_passed() {
        let mut roomy = WorkBudget::new(WorkCost {
            work: 100,
            bytes: 100,
        });
        assert_eq!(
            check_within(10, &mut roomy, || Ok(())),
            Ok(EvidenceCheck::Checked)
        );
        let mut tight = WorkBudget::new(WorkCost { work: 5, bytes: 5 });
        assert_eq!(
            check_within(10, &mut tight, || Ok(())),
            Ok(EvidenceCheck::NotRun)
        );
        assert!(check_within(1, &mut roomy, || Err(LedgerError::TooFewLines)).is_err());
    }
}

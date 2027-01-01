//! One operation id used again with other content is a conflict. It makes no new entry and is not a retry.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;
use crate::transaction::idempotency::duplicate_equivalence::content_digest;

pub fn check_reuse(
    bound: &Digest,
    arriving: &Entry,
    budget: &mut WorkBudget,
) -> Result<(), LedgerError> {
    if content_digest(arriving, budget)? != *bound {
        return Err(LedgerError::ConflictingRepeat {
            operation: arriving.operation.to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, entry, line};

    #[test]
    fn the_same_operation_with_another_amount_is_a_conflict() {
        let first = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let bound = content_digest(&first, &mut budget()).unwrap();
        assert!(check_reuse(&bound, &first, &mut budget()).is_ok());
        let changed = entry(
            "b",
            "e",
            vec![line("1", "cash", "6", "0"), line("2", "sales", "0", "6")],
        );
        assert!(matches!(
            check_reuse(&bound, &changed, &mut budget()),
            Err(LedgerError::ConflictingRepeat { .. })
        ));
    }
}

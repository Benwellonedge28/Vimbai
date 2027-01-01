//! What making canonical bytes cost. The encoder charges every field; when the budget runs out there are no bytes and no digest, never
//! a digest of part of a record.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::journal_encoding::encode_journal;
use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;

/// The bytes' length and the work spent making them, or the refusal when the budget ran out.
pub fn canonical_cost(
    entry: &Entry,
    sequence: u64,
    predecessor: Digest,
    budget: &mut WorkBudget,
) -> Result<(u64, u64), LedgerError> {
    let before = budget.work_left();
    let bytes = encode_journal(entry, sequence, &predecessor.bytes, budget)?;
    Ok((bytes.bytes().len() as u64, before - budget.work_left()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::tests::{budget, entry, line, scope};
    use vimbai_common::validation::WorkCost;

    #[test]
    fn a_record_too_costly_for_the_budget_gives_no_bytes_at_all() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let (length, work) = canonical_cost(&one, 1, start, &mut budget()).unwrap();
        assert!(length > 0 && work > 0);
        let mut small = WorkBudget::new(WorkCost {
            work: work - 1,
            bytes: 1_000_000,
        });
        assert_eq!(
            canonical_cost(&one, 1, start, &mut small),
            Err(LedgerError::BudgetExhausted)
        );
    }
}

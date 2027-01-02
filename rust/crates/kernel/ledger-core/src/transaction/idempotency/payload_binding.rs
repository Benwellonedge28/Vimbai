//! An operation is bound to the exact content it was first sent with, by digest. Two sendings with the same description and total but
//! other lines are different content.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;
use crate::transaction::idempotency::duplicate_equivalence::content_digest;

pub fn same_payload(
    bound: &Digest,
    arriving: &Entry,
    budget: &mut WorkBudget,
) -> Result<bool, LedgerError> {
    Ok(content_digest(arriving, budget)? == *bound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, entry, line};

    #[test]
    fn the_same_summary_over_other_lines_is_other_content() {
        let first = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let bound = content_digest(&first, &mut budget()).unwrap();
        assert_eq!(same_payload(&bound, &first, &mut budget()), Ok(true));
        let other = entry(
            "b",
            "e",
            vec![line("1", "bank", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert_eq!(same_payload(&bound, &other, &mut budget()), Ok(false));
    }
}

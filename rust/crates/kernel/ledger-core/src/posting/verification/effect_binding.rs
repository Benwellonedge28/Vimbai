//! An effect belongs to the intent it came from: the same entry content, not merely the same total. An effect with the right total but
//! other lines is not this intent's effect.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;
use crate::posting::intent::PostingIntent;
use crate::transaction::idempotency::duplicate_equivalence::content_digest;

pub fn bound_to(
    intent: &PostingIntent,
    committed: &Entry,
    budget: &mut WorkBudget,
) -> Result<bool, LedgerError> {
    Ok(intent.entry.id == committed.id
        && content_digest(&intent.entry, budget)? == content_digest(committed, budget)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::source::EntrySource;
    use crate::tests::{budget, entry, line};

    #[test]
    fn the_same_total_over_other_lines_is_not_the_intents_effect() {
        let wanted = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let intent = PostingIntent {
            entry: wanted.clone(),
            source: EntrySource {
                namespace: "s".into(),
                id: "x".into(),
                revision: 1,
            },
        };
        assert_eq!(bound_to(&intent, &wanted, &mut budget()), Ok(true));
        let other = entry(
            "b",
            "e",
            vec![line("1", "bank", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert_eq!(bound_to(&intent, &other, &mut budget()), Ok(false));
    }
}

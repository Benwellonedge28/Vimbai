//! Checking a reclassification as a whole: it names its original, moves from the named source to a named destination, stays within what
//! may be moved, and takes out exactly what it puts in. The check changes nothing.

use crate::corrections::original_binding::{check_binding, OriginalBinding};
use crate::corrections::reclassification::conservation::check_reclassification;
use crate::corrections::reclassification::destination::{check_destination, Destination};
use crate::corrections::reclassification::source::Source;
use crate::foundation::errors::LedgerError;
use crate::integrity::hash_chains::Committed;
use crate::model::entry::Entry;

pub fn verify_reclassification(
    entry: &Entry,
    original: &OriginalBinding,
    held: &[(Entry, Committed)],
    from: &Source,
    to: &Destination,
) -> Result<(), LedgerError> {
    check_binding(original, held)?;
    check_destination(from, Some(to))?;
    let moved = entry
        .lines
        .iter()
        .find(|one| one.account.as_str() == from.account)
        .map(|one| one.credit.clone())
        .ok_or(LedgerError::CoverageMismatch)?;
    from.may_move(&moved)?;
    check_reclassification(entry, &from.account, &to.account)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};
    use vimbai_common::Money;

    #[test]
    fn a_reclassification_of_more_than_may_move_is_refused() {
        let original = entry(
            "b",
            "e1",
            vec![line("1", "travel", "40", "0"), line("2", "cash", "0", "40")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let committed = commit_entry(&original, 1, start, &mut budget()).unwrap();
        let held = [(original.clone(), committed.clone())];
        let binding = OriginalBinding {
            scope: scope("b"),
            entry: original.id.clone(),
            commitment: committed.digest,
        };
        let from = Source {
            account: "travel".into(),
            currency: "USD".into(),
            classification_edition: 1,
            eligible: Money::parse("40").unwrap(),
        };
        let to = Destination {
            account: "training".into(),
            classification_edition: 1,
        };
        let moved = entry(
            "b",
            "e2",
            vec![
                line("1", "travel", "0", "40"),
                line("2", "training", "40", "0"),
            ],
        );
        assert!(verify_reclassification(&moved, &binding, &held, &from, &to).is_ok());
        let too_much = entry(
            "b",
            "e2",
            vec![
                line("1", "travel", "0", "41"),
                line("2", "training", "41", "0"),
            ],
        );
        assert!(verify_reclassification(&too_much, &binding, &held, &from, &to).is_err());
    }
}

//! The rules a posting must pass, each on its own: exact amounts, its Book, its structure, and the accounting decision it came with. The
//! result names every rule and whether it held.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::invariants::composition::{compose, Composed};
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;
use crate::monetary::precision::validation::check_places;

pub fn posting_constraints(
    entry: &Entry,
    book: &LedgerScope,
    decision: Result<(), LedgerError>,
) -> Composed {
    compose(vec![
        ("places", check_places(entry)),
        ("book", book.require(&entry.scope)),
        ("structure", check_double_entry(entry)),
        ("decision", decision),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line, scope};

    #[test]
    fn every_rule_is_reported_and_a_missing_decision_fails_alone() {
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let result = posting_constraints(
            &one,
            &scope("b"),
            Err(LedgerError::Unreadable {
                what: "a decision",
                said: String::new(),
            }),
        );
        assert_eq!(result.passed, vec!["places", "book", "structure"]);
        assert_eq!(result.failed.len(), 1);
        assert!(posting_constraints(&one, &scope("b"), Ok(())).all_passed());
    }
}

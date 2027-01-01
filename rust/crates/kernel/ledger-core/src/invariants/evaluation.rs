//! Running the invariants on an entry: each check runs on its own, every breach is collected rather than stopping at the first, and the
//! breaches come back in order, line breaches first.

use crate::foundation::errors::LedgerError;
use crate::invariants::double_entry::{balance, line_structure};
use crate::invariants::identity::line_identity::check_line_ids;
use crate::invariants::violations::{in_order, Violation};
use crate::model::entry::Entry;
use crate::monetary::precision::validation::check_places;

/// One invariant check over an entry.
type Check = fn(&Entry) -> Result<(), LedgerError>;

pub fn evaluate(entry: &Entry) -> Vec<Violation> {
    let checks: [Check; 4] = [
        check_places,
        line_structure::check,
        balance::check,
        check_line_ids,
    ];
    in_order(
        checks
            .iter()
            .filter_map(|check| check(entry).err())
            .map(Violation::of)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn every_breach_is_found_and_the_line_breach_comes_first() {
        let bad = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "5", "0"),
                line("2", "sales", "0", "4.0000001"),
            ],
        );
        let found = evaluate(&bad);
        assert!(found.len() >= 2);
        assert_eq!(found[0].line, Some(2));
        let fine = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(evaluate(&fine).is_empty());
    }
}

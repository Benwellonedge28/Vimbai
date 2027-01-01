//! The old reversal check, kept for its callers, beside the current whole-reversal rule. Where the two disagree, the current rule decides;
//! the old answer is reported but never relied on.

use crate::corrections::reversal::exact_match::exact_mirror;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct ReversalAnswers {
    pub legacy_totals_match: bool,
    pub current_exact_mirror: bool,
}

pub fn both_answers(original: &Entry, reversal: &Entry) -> ReversalAnswers {
    let total = |entry: &Entry| vimbai_common::Money::sum(entry.lines.iter().map(|one| &one.debit));
    ReversalAnswers {
        legacy_totals_match: total(original) == total(reversal),
        current_exact_mirror: exact_mirror(original, reversal),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn equal_totals_satisfy_the_old_view_but_not_the_current_rule() {
        let original = entry(
            "b",
            "e1",
            vec![
                line("1", "cash", "25", "0"),
                line("2", "cash", "25", "0"),
                line("3", "sales", "0", "50"),
            ],
        );
        let merged = entry(
            "b",
            "r1",
            vec![line("1", "cash", "0", "50"), line("3", "sales", "50", "0")],
        );
        assert_eq!(
            both_answers(&original, &merged),
            ReversalAnswers {
                legacy_totals_match: true,
                current_exact_mirror: false
            }
        );
    }
}

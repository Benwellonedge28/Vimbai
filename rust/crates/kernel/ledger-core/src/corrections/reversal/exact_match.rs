//! A reversal matches its original exactly: line for line, same account, currency and dimensions, amounts swapped, and as many of each.
//! This puts the reversal bindings together; the full check with the Book's history is in `full_reversal`.

use crate::corrections::reversal::dimension_binding::same_dimensions;
use crate::corrections::reversal::line_multiplicity::same_multiplicity;
use crate::model::entry::Entry;

pub fn exact_mirror(original: &Entry, reversal: &Entry) -> bool {
    if !same_multiplicity(&original.lines, &reversal.lines) {
        return false;
    }
    original.lines.iter().all(|one| {
        reversal.lines.iter().any(|mirror| {
            mirror.account == one.account
                && mirror.currency == one.currency
                && mirror.debit == one.credit
                && mirror.credit == one.debit
                && same_dimensions(one, mirror)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn only_the_whole_swapped_entry_is_an_exact_mirror() {
        let original = entry(
            "b",
            "e1",
            vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        );
        let mirror = entry(
            "b",
            "r1",
            vec![line("1", "cash", "0", "10"), line("2", "sales", "10", "0")],
        );
        assert!(exact_mirror(&original, &mirror));
        let part = entry(
            "b",
            "r1",
            vec![line("1", "cash", "0", "4"), line("2", "sales", "4", "0")],
        );
        assert!(!exact_mirror(&original, &part));
    }
}

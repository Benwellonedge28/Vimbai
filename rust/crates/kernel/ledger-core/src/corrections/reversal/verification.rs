//! Checking a reversal that was given, without applying it: an exact mirror of its original, or the reason it is not, or a note that the
//! original was not available to compare.

use crate::corrections::reversal::exact_match::exact_mirror;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub enum ReversalCheck {
    ExactMirror,
    NotAMirror,
    OriginalNotGiven,
}

pub fn check_reversal(reversal: &Entry, original: Option<&Entry>) -> ReversalCheck {
    match original {
        None => ReversalCheck::OriginalNotGiven,
        Some(one)
            if one.scope == reversal.scope
                && reversal.reverses.as_ref() == Some(&one.id)
                && exact_mirror(one, reversal) =>
        {
            ReversalCheck::ExactMirror
        }
        Some(_) => ReversalCheck::NotAMirror,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_reversal_is_a_mirror_a_mismatch_or_unchecked_for_want_of_its_original() {
        let original = entry(
            "b",
            "e1",
            vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        );
        let mut mirror = entry(
            "b",
            "r1",
            vec![line("1", "cash", "0", "10"), line("2", "sales", "10", "0")],
        );
        mirror.reverses = Some(original.id.clone());
        assert_eq!(
            check_reversal(&mirror, Some(&original)),
            ReversalCheck::ExactMirror
        );
        assert_eq!(
            check_reversal(&mirror, None),
            ReversalCheck::OriginalNotGiven
        );
        let mut half = entry(
            "b",
            "r1",
            vec![line("1", "cash", "0", "5"), line("2", "sales", "5", "0")],
        );
        half.reverses = Some(original.id.clone());
        assert_eq!(
            check_reversal(&half, Some(&original)),
            ReversalCheck::NotAMirror
        );
    }
}

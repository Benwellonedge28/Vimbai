//! References from one Book to another, matched by the target's id alone. Every source must find its target by that id;
//! a name that matches is not a match.

use std::collections::BTreeSet;

use crate::foundation::identity::BookId;

/// Sources whose target id is not among the Books known.
pub fn unmatched<'a>(
    references: &'a [(BookId, BookId)],
    known: &BTreeSet<BookId>,
) -> Vec<&'a BookId> {
    references
        .iter()
        .filter(|(_, target)| !known.contains(target))
        .map(|(source, _)| source)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_target_is_reported_by_source() {
        let id = |text: &str| BookId::parse(text).unwrap();
        let known: BTreeSet<BookId> = [id("t1")].into();
        let references = [(id("s1"), id("t1")), (id("s2"), id("t2"))];
        assert_eq!(unmatched(&references, &known), [&id("s2")]);
    }
}

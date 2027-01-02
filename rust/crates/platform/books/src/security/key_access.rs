//! Whether a package's content may be shown: only with the key owner's evidence for this exact Book and edition. A key
//! reference's name is not that evidence.

use crate::contracts::Outcome;

pub fn may_show(
    book: &str,
    edition: u32,
    evidence: &Outcome<(String, u32)>,
    _reference_label: &str,
) -> bool {
    matches!(evidence.qualified(), Some((for_book, for_edition)) if for_book == book && *for_edition == edition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_not_evidence() {
        assert!(!may_show(
            "b",
            2,
            &Outcome::Unresolved("none".into()),
            "book-b-key"
        ));
        assert!(!may_show(
            "b",
            2,
            &Outcome::Qualified(("b".into(), 1)),
            "book-b-key"
        ));
        assert!(may_show("b", 2, &Outcome::Qualified(("b".into(), 2)), "x"));
    }
}

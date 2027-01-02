//! Whether a Book carries on after a change. The same owner changing the Book's type keeps the same Book; a different
//! legal owner starts a new Book and takes nothing of the old one with it.

use crate::contracts::{Binding, Stage};

/// The effect of a change on a Book's continuity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Continuity {
    SameBook,
    NewBook,
}

pub fn after_change(same_legal_owner: bool) -> Continuity {
    if same_legal_owner {
        Continuity::SameBook
    } else {
        Continuity::NewBook
    }
}

/// An ownership record counts only applied and verified, for the Book and edition it names.
pub fn record_counts(record: &Binding, stage: Stage, verified: bool, asked: &Binding) -> bool {
    record == asked && stage == Stage::Applied && verified
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn a_type_change_keeps_the_book_and_a_new_owner_does_not() {
        assert_eq!(after_change(true), Continuity::SameBook);
        assert_eq!(after_change(false), Continuity::NewBook);
        let binding = Binding::new(&BookId::parse("b").unwrap(), 1);
        assert!(!record_counts(&binding, Stage::Planned, true, &binding));
    }
}

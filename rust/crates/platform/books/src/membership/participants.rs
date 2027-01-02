//! The people and organisations in a Book, bound to its scope and edition. A change of profile under the same owner
//! keeps the Book; a change of legal owner makes a new Book, and nothing of the old one comes with it unless someone
//! moves it on purpose.

use crate::contracts::{Binding, Stage};
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub binding: Binding,
    pub party: String,
    pub stage: Stage,
    pub verified: bool,
}

/// Whether a participant counts now: applied and verified for this Book and edition.
pub fn counts(participant: &Participant, binding: &Binding) -> bool {
    participant.binding == *binding && participant.stage == Stage::Applied && participant.verified
}

/// The Book after an ownership change. The same owner keeps the Book; a new legal owner gets a new one.
pub fn book_after(book: &BookId, same_owner: bool) -> BookId {
    if same_owner {
        book.clone()
    } else {
        BookId::fresh()
    }
}

/// Whether a change of legal owner moves balances, stock or grants by itself. It never does.
pub fn carries_over_on_new_owner() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_legal_owner_starts_a_new_book() {
        let book = BookId::parse("b").unwrap();
        assert_eq!(book_after(&book, true), book);
        assert_ne!(book_after(&book, false), book);
        assert!(!carries_over_on_new_owner());
        let binding = Binding::new(&book, 1);
        let planned = Participant {
            binding: binding.clone(),
            party: "coop".into(),
            stage: Stage::Planned,
            verified: true,
        };
        assert!(!counts(&planned, &binding));
        assert!(counts(
            &Participant {
                stage: Stage::Applied,
                ..planned
            },
            &binding
        ));
    }
}

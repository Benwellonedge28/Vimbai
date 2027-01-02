//! The contracts Books holds other owners to. Books asks; it never answers for identity, tenancy, keys, signing,
//! storage or sync itself, and never builds a cryptographic primitive of its own. Every answer comes back as an
//! [`Outcome`], so a missing or partial answer is said, and is never read as a yes.

use crate::foundation::identity::BookId;

pub mod authorization_provider;
pub mod book_repository;
pub mod component_provider;
pub mod content_provider;
pub mod document_provider;
pub mod encryption_provider;
pub mod entitlement_provider;
pub mod event_provider;
pub mod identity_provider;
pub mod key_provider;
pub mod ledger_provider;
pub mod resource_provider;
pub mod signing_provider;
pub mod snapshot_provider;
pub mod storage_provider;
pub mod synchronisation_provider;
pub mod tenancy_provider;
pub mod transaction;
pub mod verification_provider;

/// What an owner answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<T> {
    /// The owner answered and stands behind the answer.
    Qualified(T),
    /// The owner answered, but not with evidence that qualifies (a request, a partial result).
    Unqualified(String),
    /// The owner cannot tell, or the question names something it does not know.
    Unresolved(String),
    /// No owner could be asked.
    Unavailable(String),
}

impl<T> Outcome<T> {
    /// The answer, only when it qualifies.
    pub fn qualified(&self) -> Option<&T> {
        match self {
            Outcome::Qualified(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_qualified(&self) -> bool {
        matches!(self, Outcome::Qualified(_))
    }
}

/// Where a record an owner keeps for Books stands. Planned, applied and interrupted work are never mixed up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Planned,
    Applied,
    Interrupted,
}

/// What a provider's record is bound to: one Book, one edition of what it describes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub book: BookId,
    pub edition: u32,
}

impl Binding {
    pub fn new(book: &BookId, edition: u32) -> Self {
        Binding {
            book: book.clone(),
            edition,
        }
    }

    /// Whether an answer bound here speaks for the Book and edition asked about.
    pub fn answers(&self, book: &BookId, edition: u32) -> bool {
        &self.book == book && self.edition == edition
    }
}

/// An owner's typed result about a package: qualified only if it is bound to exactly the package and edition asked.
pub fn bound_result<T: Clone>(asked: &Binding, answer: &Outcome<(Binding, T)>) -> Outcome<T> {
    match answer {
        Outcome::Qualified((binding, value)) if binding == asked => {
            Outcome::Qualified(value.clone())
        }
        Outcome::Qualified(_) => {
            Outcome::Unqualified("The answer is bound to another Book or edition.".to_owned())
        }
        Outcome::Unqualified(why) => Outcome::Unqualified(why.clone()),
        Outcome::Unresolved(why) => Outcome::Unresolved(why.clone()),
        Outcome::Unavailable(why) => Outcome::Unavailable(why.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_for_another_edition_does_not_qualify() {
        let book = BookId::parse("b").unwrap();
        let asked = Binding::new(&book, 2);
        assert!(
            bound_result(&asked, &Outcome::Qualified((Binding::new(&book, 2), 7))).is_qualified()
        );
        let other = bound_result(&asked, &Outcome::Qualified((Binding::new(&book, 1), 7)));
        assert!(matches!(other, Outcome::Unqualified(_)));
        assert_eq!(other.qualified(), None);
    }
}

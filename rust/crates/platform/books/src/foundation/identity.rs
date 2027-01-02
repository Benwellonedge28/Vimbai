//! A Book's id. It is stable through a restore of the same Book, a rename and an approved change of type; an independent
//! copy is a new Book and gets a new id.

use std::fmt;

use crate::errors::BookError;

/// The canonical id of a Book, as the registry holds it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BookId(String);

impl BookId {
    /// An id read from a record. Empty or padded text is not an id.
    pub fn parse(text: &str) -> Result<Self, BookError> {
        let trimmed = text.trim();
        if trimmed.is_empty() || trimmed != text || trimmed.chars().any(char::is_control) {
            return Err(BookError::InvalidDescriptor(
                "A Book id is a non-empty value with nothing around it.".into(),
            ));
        }
        Ok(BookId(trimmed.to_owned()))
    }

    /// A new id for a Book that did not exist before, such as an independent copy.
    pub fn fresh() -> Self {
        BookId(vimbai_common::ids::service_id())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BookId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What happened to a Book, and so which id it carries afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Continuity {
    /// The same Book restored from its own backup.
    SameBookRestore,
    /// The Book renamed.
    Renamed,
    /// The Book's type changed by an approved reclassification.
    Reclassified,
    /// A separate Book made from this one's contents.
    IndependentCopy,
}

/// The id the Book carries after `what` happened to it.
pub fn id_after(original: &BookId, what: Continuity) -> BookId {
    match what {
        Continuity::SameBookRestore | Continuity::Renamed | Continuity::Reclassified => {
            original.clone()
        }
        Continuity::IndependentCopy => BookId::fresh(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_id_survives_restore_rename_and_reclassification_and_a_copy_gets_its_own() {
        let book = BookId::parse("book-7").unwrap();
        for kept in [
            Continuity::SameBookRestore,
            Continuity::Renamed,
            Continuity::Reclassified,
        ] {
            assert_eq!(id_after(&book, kept), book);
        }
        assert_ne!(id_after(&book, Continuity::IndependentCopy), book);
        assert!(BookId::parse("").is_err());
        assert!(BookId::parse(" book-7").is_err());
    }
}

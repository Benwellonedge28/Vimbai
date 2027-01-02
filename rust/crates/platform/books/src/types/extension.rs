//! A type this engine does not know, as a later version or another deployment might write it. It is kept and reported as
//! unsupported; the Books this engine does know are not touched.

use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;

/// What a stored type id is to this engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known {
    Launch(BookTypeId),
    /// Written by something newer, kept verbatim.
    Unsupported(String),
}

pub fn classify(id: &str) -> Known {
    match BookTypeId::parse(id) {
        Ok(profile) => Known::Launch(profile),
        Err(_) => Known::Unsupported(id.to_owned()),
    }
}

/// Whether a Book with this type may be written here. An unsupported type is readable and never written over.
pub fn require_writable(known: &Known) -> Result<BookTypeId, BookError> {
    match known {
        Known::Launch(profile) => Ok(*profile),
        Known::Unsupported(id) => Err(BookError::UnsupportedEdition(format!(
            "This Book's type, {id}, is newer than this engine, so it can be read but not changed here."
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_type_is_kept_readable_and_launch_types_are_unaffected() {
        let later = classify("vimbai.book.cooperative");
        assert_eq!(later, Known::Unsupported("vimbai.book.cooperative".into()));
        assert!(require_writable(&later).is_err());
        assert_eq!(
            require_writable(&classify(BookTypeId::Hustle.id())).unwrap(),
            BookTypeId::Hustle
        );
    }
}

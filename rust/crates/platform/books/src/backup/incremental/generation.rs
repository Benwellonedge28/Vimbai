//! Making an incremental backup. If its base is discontinued or belongs to another Book, it is refused by name; it is
//! not turned into a full backup without anyone asking.

use super::base_reference::{qualifies, Base};
use crate::errors::BookError;

pub fn extend(base: Option<&Base>, book: &str, generation: u64) -> Result<i64, BookError> {
    match base {
        Some(base) if qualifies(base, book, generation) => Ok(base.through_sequence),
        Some(_) => Err(BookError::Conflict(
            "The base backup belongs to another Book or generation.".into(),
        )),
        None => Err(BookError::IncompleteEvidence(
            "There is no base backup to build on; a full backup is needed.".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_base_is_refused() {
        let base = Base {
            book: "b".into(),
            generation: 1,
            through_sequence: 40,
        };
        assert_eq!(extend(Some(&base), "b", 1).unwrap(), 40);
        assert!(extend(Some(&base), "c", 1).is_err());
        assert!(extend(None, "b", 1).is_err());
    }
}

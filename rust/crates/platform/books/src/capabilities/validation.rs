//! Checking that the inputs to one capability belong together: one Book, and cuts at revisions that agree.

use crate::contracts::synchronisation_provider::Cut;
use crate::errors::BookError;

pub fn together(cuts: &[Cut]) -> Result<(), BookError> {
    let Some(first) = cuts.first() else {
        return Ok(());
    };
    if cuts.iter().any(|cut| cut.book != first.book) {
        return Err(BookError::Conflict(
            "These inputs come from different Books.".into(),
        ));
    }
    if cuts
        .iter()
        .any(|cut| cut.descriptor_revision != first.descriptor_revision)
    {
        return Err(BookError::Conflict(
            "These inputs were cut at different revisions of the Book.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn two_books_or_two_revisions_are_not_combined() {
        let cut = |book: &str, revision| Cut {
            book: BookId::parse(book).unwrap(),
            descriptor_revision: revision,
            through_sequence: 1,
        };
        assert!(together(&[cut("a", 1), cut("a", 1)]).is_ok());
        assert!(together(&[cut("a", 1), cut("b", 1)]).is_err());
        assert!(together(&[cut("a", 1), cut("a", 2)]).is_err());
    }
}

//! A Book by its stable identity. Renaming a Book does not change which Book it is, and two Books with the same name are still two.

use crate::foundation::identifiers::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookRef {
    pub book: BookId,
    /// What people call it now; not part of its identity.
    pub name: String,
}

impl BookRef {
    pub fn same_book(&self, other: &Self) -> bool {
        self.book == other.book
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renamed_book_is_the_same_book_and_two_books_of_one_name_are_two() {
        let first = BookRef {
            book: BookId::new("b1").unwrap(),
            name: "Shop".into(),
        };
        let renamed = BookRef {
            name: "Corner shop".into(),
            ..first.clone()
        };
        let namesake = BookRef {
            book: BookId::new("b2").unwrap(),
            name: "Shop".into(),
        };
        assert!(first.same_book(&renamed));
        assert!(!first.same_book(&namesake));
    }
}

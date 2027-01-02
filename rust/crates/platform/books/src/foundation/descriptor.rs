//! A Book's descriptor: its id, its type and what it is called. The id is the Book; the name and the profile are things
//! said about it.

use super::book_type::Classification;
use super::identity::BookId;

/// What a Book is, as the registry records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub id: BookId,
    pub classification: Classification,
    /// The Book's name, the person's word for it. Never its identity.
    pub name: String,
    /// The descriptor's own revision, raised on each approved change.
    pub revision: u32,
}

impl Descriptor {
    /// Whether this descriptor and another describe the same Book: by id, whatever the names say.
    pub fn same_book(&self, other: &Descriptor) -> bool {
        self.id == other.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_books_with_one_name_are_two_books_and_a_renamed_book_is_the_same_one() {
        let shop = |id: &str, name: &str| Descriptor {
            id: BookId::parse(id).unwrap(),
            classification: Classification::Unresolved { legacy_tier: None },
            name: name.into(),
            revision: 1,
        };
        assert!(!shop("a", "The Shop").same_book(&shop("b", "The Shop")));
        assert!(shop("a", "The Shop").same_book(&shop("a", "Moyo Hardware")));
    }
}

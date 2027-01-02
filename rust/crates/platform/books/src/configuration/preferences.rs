//! A person's preferences for a Book, saved under the Book's own id and their user id, never under the profile label,
//! so two Books of the same type keep their own.

use crate::foundation::identity::BookId;

/// The key a preference is stored under.
pub fn key(book: &BookId, user: &str, name: &str) -> String {
    format!("preference:{book}:{user}:{name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_books_of_one_type_keep_their_own_preferences() {
        let a = BookId::parse("a").unwrap();
        let b = BookId::parse("b").unwrap();
        assert_ne!(key(&a, "u", "theme"), key(&b, "u", "theme"));
        assert!(!key(&a, "u", "theme").contains("company"));
    }
}

//! A person's navigation preferences for a Book (pinned items, order), kept per Book. They change what is shown first,
//! never what an action does.

use crate::configuration::preferences;
use crate::foundation::identity::BookId;

pub fn pinned_key(book: &BookId, user: &str) -> String {
    preferences::key(book, user, "navigation.pinned")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_are_kept_per_book() {
        let a = BookId::parse("a").unwrap();
        let b = BookId::parse("b").unwrap();
        assert_ne!(pinned_key(&a, "u"), pinned_key(&b, "u"));
    }
}

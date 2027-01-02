//! Matching collections across a migration: by collection id, Book and owner. Two collections of the same size with
//! their owners crossed do not match.

use super::collection::Collection;

pub fn same(one: &Collection, other: &Collection) -> bool {
    one.id == other.id
        && one.book == other.book
        && one.owner == other.owner
        && one.records == other.records
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn crossed_owners_fail_even_with_equal_sizes() {
        let book = BookId::parse("b").unwrap();
        let one = Collection::new("receipts", &book, "rudo");
        let crossed = Collection {
            owner: "tariro".into(),
            ..one.clone()
        };
        assert!(same(&one, &one.clone()));
        assert!(!same(&one, &crossed));
    }
}

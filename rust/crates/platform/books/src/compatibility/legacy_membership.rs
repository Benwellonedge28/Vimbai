//! Older memberships, checked before a migration: every Book's members have to match member for member. The same number
//! of Books with their owners crossed is a broken migration, however the counts agree.

use std::collections::{BTreeMap, BTreeSet};

/// Book id to the set of (user, role) members it holds.
pub type Members = BTreeMap<String, BTreeSet<(String, String)>>;

/// Books whose members differ between the source and the copy.
pub fn crossed(source: &Members, copy: &Members) -> Vec<String> {
    let books: BTreeSet<&String> = source.keys().chain(copy.keys()).collect();
    books
        .into_iter()
        .filter(|book| source.get(*book) != copy.get(*book))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn members(pairs: &[(&str, &str)]) -> Members {
        pairs
            .iter()
            .map(|(book, owner)| {
                (
                    book.to_string(),
                    [(owner.to_string(), "owner".to_string())].into(),
                )
            })
            .collect()
    }

    #[test]
    fn equal_counts_with_owners_crossed_are_caught() {
        let source = members(&[("a", "rudo"), ("b", "tariro")]);
        let copy = members(&[("a", "tariro"), ("b", "rudo")]);
        assert_eq!(crossed(&source, &copy), ["a", "b"]);
        assert!(crossed(&source, &source.clone()).is_empty());
    }
}

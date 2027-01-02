//! The source side of a migration: every Book as an exact (id, owner) pair, grouped by the type or tier it was written
//! with, the six profiles and the older tiers each on their own.

use std::collections::{BTreeMap, BTreeSet};

use super::SourceBook;

pub fn inventory(books: &[SourceBook]) -> BTreeMap<String, BTreeSet<(String, String)>> {
    let mut grouped: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    for book in books {
        grouped
            .entry(book.type_or_tier.clone())
            .or_default()
            .insert((book.id.clone(), book.owner.clone()));
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_and_tier_keeps_its_own_pairs() {
        let book = |id: &str, owner: &str, kind: &str| SourceBook {
            id: id.into(),
            owner: owner.into(),
            type_or_tier: kind.into(),
        };
        let found = inventory(&[
            book("a", "rudo", "vimbai.book.company"),
            book("b", "tariro", "business"),
        ]);
        assert_eq!(
            found["business"],
            [("b".to_string(), "tariro".to_string())].into()
        );
        assert_eq!(found.len(), 2);
    }
}

//! Verifying a migrated collection: the same records under the same owner. Equal counts after the owners were swapped
//! are not a match.

use super::collection::Collection;
use super::identity;

pub fn verified(source: &[Collection], copy: &[Collection]) -> bool {
    source.len() == copy.len()
        && source
            .iter()
            .all(|one| copy.iter().any(|other| identity::same(one, other)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn swapped_owners_do_not_verify() {
        let book = BookId::parse("b").unwrap();
        let a = Collection::new("a", &book, "rudo");
        let b = Collection::new("b", &book, "tariro");
        let swapped = [
            Collection {
                owner: "tariro".into(),
                ..a.clone()
            },
            Collection {
                owner: "rudo".into(),
                ..b.clone()
            },
        ];
        assert!(verified(&[a.clone(), b.clone()], &[b.clone(), a.clone()]));
        assert!(!verified(&[a, b], &swapped));
    }
}

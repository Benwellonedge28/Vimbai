//! Carrying an older Book's settings across. Each setting stays with the Book and owner it belonged to; the same number
//! of settings on the other side proves nothing.

use std::collections::BTreeSet;

/// A setting's identity: its Book, its owner and its key.
pub type Lineage = (String, String, String);

/// Settings whose Book, owner or key did not come across intact.
pub fn broken(source: &[Lineage], copy: &[Lineage]) -> Vec<Lineage> {
    let copied: BTreeSet<&Lineage> = copy.iter().collect();
    source
        .iter()
        .filter(|one| !copied.contains(one))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_counts_under_other_owners_are_broken() {
        let line =
            |book: &str, owner: &str| (book.to_string(), owner.to_string(), "currency".to_string());
        let source = [line("a", "rudo"), line("b", "tariro")];
        let swapped = [line("a", "tariro"), line("b", "rudo")];
        assert_eq!(broken(&source, &swapped).len(), 2);
        assert!(broken(&source, &source).is_empty());
    }
}

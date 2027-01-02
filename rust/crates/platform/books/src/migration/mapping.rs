//! Mapping source Books to target Books by their stable ids only. An owner from elsewhere is never matched by a name or
//! by totals that agree.

use std::collections::BTreeMap;

use super::SourceBook;

/// Target Book for each source Book, matched by id. Source Books with no target by id are listed apart.
pub fn by_id<'a>(
    source: &'a [SourceBook],
    target_ids: &[&str],
) -> (BTreeMap<&'a str, &'a str>, Vec<&'a str>) {
    let mut mapped = BTreeMap::new();
    let mut unmapped = Vec::new();
    for book in source {
        if target_ids.contains(&book.id.as_str()) {
            mapped.insert(book.id.as_str(), book.id.as_str());
        } else {
            unmapped.push(book.id.as_str());
        }
    }
    (mapped, unmapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_alike_is_not_a_match() {
        let source = [SourceBook {
            id: "b-1".into(),
            owner: "Rudo M".into(),
            type_or_tier: "personal".into(),
        }];
        let (mapped, unmapped) = by_id(&source, &["Rudo M"]);
        assert!(mapped.is_empty());
        assert_eq!(unmapped, ["b-1"]);
    }
}

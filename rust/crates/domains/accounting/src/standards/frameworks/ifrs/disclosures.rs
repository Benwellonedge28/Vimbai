//! IFRS disclosures: the approved disclosure requirements of an edition, mapped to authorised evidence. Content missing
//! for this edition is not borrowed from an earlier one.

use std::collections::BTreeMap;

pub fn content<'a>(
    by_edition: &'a BTreeMap<(&str, &str), &str>,
    edition: &str,
    requirement: &str,
) -> Result<&'a str, String> {
    by_edition
        .get(&(edition, requirement))
        .copied()
        .ok_or_else(|| format!("{requirement} has no content for edition {edition}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_earlier_edition_does_not_fill_a_gap() {
        let content_map = BTreeMap::from([(("2025", "leases"), "lease note v2025")]);
        assert!(content(&content_map, "2026", "leases").is_err());
        assert_eq!(
            content(&content_map, "2025", "leases").unwrap(),
            "lease note v2025"
        );
    }
}

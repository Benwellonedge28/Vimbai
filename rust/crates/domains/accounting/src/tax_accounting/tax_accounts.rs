//! Tax accounts: the Book's approved chart mapping decides the account, not the label an authority's portal uses.

use std::collections::BTreeMap;

pub fn account<'a>(
    mapping: &'a BTreeMap<(&str, &str), &str>,
    kind: &str,
    jurisdiction: &str,
    _portal_label: &str,
) -> Option<&'a str> {
    mapping.get(&(kind, jurisdiction)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_portal_label_does_not_decide() {
        let mapping = BTreeMap::from([(("vat", "ZW"), "vat-output-zw")]);
        assert_eq!(
            account(&mapping, "vat", "ZW", "Sales tax"),
            Some("vat-output-zw")
        );
        assert_eq!(account(&mapping, "vat", "ZA", "VAT"), None);
    }
}

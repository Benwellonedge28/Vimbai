//! Classifying a subsidiary entry: the posting purpose comes from the approved rule version, and the source's own label is
//! kept as it was seen. The label Sale under editions E1 and E2 keeps whichever edition classified it.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub struct Classified {
    pub purpose: String,
    pub edition: String,
    pub source_label: String,
}

pub fn classify(
    rules: &BTreeMap<(&str, &str), &str>,
    edition: &str,
    label: &str,
) -> Option<Classified> {
    rules.get(&(edition, label)).map(|purpose| Classified {
        purpose: (*purpose).into(),
        edition: edition.into(),
        source_label: label.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_edition_keeps_its_own_classification() {
        let rules = BTreeMap::from([(("E1", "Sale"), "sales"), (("E2", "Sale"), "consignment")]);
        assert_eq!(classify(&rules, "E1", "Sale").unwrap().purpose, "sales");
        assert_eq!(
            classify(&rules, "E2", "Sale").unwrap().purpose,
            "consignment"
        );
    }
}

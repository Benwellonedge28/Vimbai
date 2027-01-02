//! IFRS presentation: the presentation mapping in force and the identifiers of required information. A generic statement
//! format is never substituted quietly.

use std::collections::BTreeMap;

pub fn mapping<'a>(
    mappings: &'a BTreeMap<&str, Vec<&'a str>>,
    edition: &str,
) -> Result<&'a [&'a str], String> {
    mappings.get(edition).map(Vec::as_slice).ok_or_else(|| {
        format!("Edition {edition} has no presentation mapping; no generic format is used instead.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_mapping_means_no_statement() {
        let mappings = BTreeMap::from([(
            "2026",
            vec![
                "statement of financial position",
                "statement of profit or loss",
            ],
        )]);
        assert_eq!(mapping(&mappings, "2026").unwrap().len(), 2);
        assert!(mapping(&mappings, "2027").is_err());
    }
}

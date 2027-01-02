//! Presentation classes: recognised elements map to named lines through an explicit mapping in force. An element with no
//! mapping is not quietly put under "other".

use std::collections::BTreeMap;

pub fn classify<'a>(
    mapping: &'a BTreeMap<&str, &str>,
    elements: &[&'a str],
) -> Result<Vec<(&'a str, &'a str)>, Vec<&'a str>> {
    let unmapped: Vec<&str> = elements
        .iter()
        .filter(|element| !mapping.contains_key(*element))
        .copied()
        .collect();
    if !unmapped.is_empty() {
        return Err(unmapped);
    }
    Ok(elements
        .iter()
        .map(|element| (*element, mapping[element]))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmapped_element_is_not_other() {
        let mapping = BTreeMap::from([("cash", "Cash and equivalents")]);
        assert_eq!(
            classify(&mapping, &["cash"]).unwrap(),
            vec![("cash", "Cash and equivalents")]
        );
        assert_eq!(
            classify(&mapping, &["cash", "crypto"]).unwrap_err(),
            vec!["crypto"]
        );
    }
}

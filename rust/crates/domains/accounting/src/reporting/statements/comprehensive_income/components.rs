//! Components of comprehensive income, mapped by approved class with their posting or reclassification evidence at the
//! cutoff.

use std::collections::BTreeMap;

pub fn component<'a>(mapping: &'a BTreeMap<&str, &str>, class: &str) -> Result<&'a str, String> {
    mapping
        .get(class)
        .copied()
        .ok_or_else(|| format!("{class} has no comprehensive income component."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_map_to_components() {
        let mapping = BTreeMap::from([
            ("revaluation_reserve", "other comprehensive income"),
            ("revenue", "profit or loss"),
        ]);
        assert_eq!(
            component(&mapping, "revaluation_reserve").unwrap(),
            "other comprehensive income"
        );
        assert!(component(&mapping, "cash").is_err());
    }
}

//! Classification: which accounting class a fact falls in, chosen by the treatment that applies. The words in a request
//! or a payment label never choose it.

use std::collections::BTreeMap;

/// Classes a treatment allows, keyed by the fact's semantic kind.
pub struct ClassMap(pub BTreeMap<(String, String), String>);

impl ClassMap {
    /// The class for this treatment and kind, or why there is none. The label is read for nothing.
    pub fn classify(&self, treatment: &str, kind: &str, _label: &str) -> Result<String, String> {
        self.0
            .get(&(treatment.to_owned(), kind.to_owned()))
            .cloned()
            .ok_or_else(|| format!("The {treatment} treatment has no class for a {kind}."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_does_not_choose_the_class() {
        let map = ClassMap(BTreeMap::from([(
            ("revenue".into(), "sale".into()),
            "income".into(),
        )]));
        assert_eq!(
            map.classify("revenue", "sale", "loan repayment").unwrap(),
            "income"
        );
        assert!(map.classify("revenue", "transfer", "sale").is_err());
    }
}

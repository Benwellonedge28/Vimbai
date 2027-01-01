//! A stored record keeps its original fields for ever. An amendment is stored beside it and linked; reading the record shows both, the
//! original unchanged.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    pub id: String,
    pub fields: BTreeMap<String, String>,
    pub amendments: Vec<String>,
}

impl Stored {
    /// Links an amendment; the original fields are not touched.
    pub fn amended_by(&mut self, amendment: &str) {
        self.amendments.push(amendment.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amendment_is_linked_and_the_original_category_stays() {
        let mut record = Stored {
            id: "A".into(),
            fields: BTreeMap::from([("category".to_owned(), "K".to_owned())]),
            amendments: Vec::new(),
        };
        record.amended_by("A-1");
        assert_eq!(record.fields["category"], "K");
        assert_eq!(record.amendments, vec!["A-1".to_owned()]);
    }
}

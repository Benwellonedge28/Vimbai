//! A dimension a line is tagged with, such as a department or a project: a key and a value, both named. A key holds one value on a line.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DimensionRef {
    pub key: String,
    pub value: String,
}

impl DimensionRef {
    pub fn new(key: &str, value: &str) -> Result<Self, LedgerError> {
        if key.trim().is_empty() || value.trim().is_empty() {
            return Err(LedgerError::Unreadable {
                what: "a dimension with a key and a value",
                said: key.to_owned(),
            });
        }
        Ok(Self {
            key: key.to_owned(),
            value: value.to_owned(),
        })
    }
}

/// The dimensions of a line, refusing a key given twice.
pub fn dimensions_of(given: &[DimensionRef]) -> Result<BTreeMap<String, String>, LedgerError> {
    let mut out = BTreeMap::new();
    for one in given {
        if out.insert(one.key.clone(), one.value.clone()).is_some() {
            return Err(LedgerError::DuplicateKey {
                key: one.key.clone(),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dimension_needs_a_key_and_a_value_and_a_key_holds_one_value() {
        assert!(DimensionRef::new("", "sales").is_err());
        assert!(DimensionRef::new("department", " ").is_err());
        let sales = DimensionRef::new("department", "sales").unwrap();
        let north = DimensionRef::new("region", "north").unwrap();
        assert_eq!(dimensions_of(&[sales.clone(), north]).unwrap().len(), 2);
        let twice = DimensionRef::new("department", "admin").unwrap();
        assert!(matches!(
            dimensions_of(&[sales, twice]),
            Err(LedgerError::DuplicateKey { .. })
        ));
    }
}

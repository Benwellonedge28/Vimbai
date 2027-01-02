//! A posting must carry every dimension its schema requires. A draft may be missing some; it says which are still unresolved and stays a
//! draft until they are given.

use std::collections::BTreeMap;

use crate::dimensions::schema_reference::DimensionSchema;
use crate::foundation::errors::LedgerError;

/// The required keys this line does not carry.
pub fn unresolved(schema: &DimensionSchema, given: &BTreeMap<String, String>) -> Vec<String> {
    schema
        .keys
        .iter()
        .filter(|(key, rule)| rule.required && !given.contains_key(*key))
        .map(|(key, _)| key.clone())
        .collect()
}

/// For a posting: every required key present.
pub fn check_required(
    schema: &DimensionSchema,
    given: &BTreeMap<String, String>,
) -> Result<(), LedgerError> {
    match unresolved(schema, given).first() {
        None => Ok(()),
        Some(key) => Err(LedgerError::Unreadable {
            what: "a required dimension",
            said: key.clone(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;

    #[test]
    fn a_posting_without_a_required_dimension_is_refused_and_a_draft_lists_it() {
        let none = BTreeMap::new();
        assert!(check_required(&schema(), &none).is_err());
        assert_eq!(unresolved(&schema(), &none), vec!["department".to_owned()]);
        let given = BTreeMap::from([("department".to_owned(), "sales".to_owned())]);
        assert!(check_required(&schema(), &given).is_ok());
    }
}

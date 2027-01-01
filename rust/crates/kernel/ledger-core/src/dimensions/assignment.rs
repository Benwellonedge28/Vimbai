//! Whether a line's dimension values are ones its schema allows: each key must be in the schema and each value one of that key's members.

use std::collections::BTreeMap;

use crate::dimensions::schema_reference::DimensionSchema;
use crate::foundation::errors::LedgerError;

pub fn check_assignment(
    schema: &DimensionSchema,
    given: &BTreeMap<String, String>,
) -> Result<(), LedgerError> {
    for (key, value) in given {
        let rule = schema
            .keys
            .get(key)
            .ok_or_else(|| LedgerError::Unreadable {
                what: "a dimension the schema has",
                said: key.clone(),
            })?;
        if !rule.members.contains(value) {
            return Err(LedgerError::Unreadable {
                what: "a value the dimension allows",
                said: key.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;

    #[test]
    fn only_keys_in_the_schema_and_values_they_allow_are_accepted() {
        let line = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        assert!(check_assignment(&schema(), &line(&[("department", "sales")])).is_ok());
        assert!(check_assignment(&schema(), &line(&[("department", "marketing")])).is_err());
        assert!(check_assignment(&schema(), &line(&[("project", "x")])).is_err());
    }
}

//! Rules across dimensions, checked on exactly what a line carries: when one key has a value, another key must have one of a set.
//! A missing key is not guessed; a rule on a key the line does not carry is a breach only if that key is required.

use std::collections::BTreeMap;

use crate::dimensions::schema_reference::DimensionSchema;
use crate::foundation::errors::LedgerError;

pub fn check_combinations(
    schema: &DimensionSchema,
    given: &BTreeMap<String, String>,
) -> Result<(), LedgerError> {
    for rule in &schema.combinations {
        if given.get(&rule.key) != Some(&rule.value) {
            continue;
        }
        if let Some(then) = given.get(&rule.then_key) {
            if !rule.allowed.contains(then) {
                return Err(LedgerError::Unreadable {
                    what: "a combination of dimensions the schema allows",
                    said: format!("{} with {}", rule.key, rule.then_key),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;

    #[test]
    fn sales_may_only_be_in_the_north() {
        let line = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        assert!(check_combinations(
            &schema(),
            &line(&[("department", "sales"), ("region", "north")])
        )
        .is_ok());
        assert!(check_combinations(
            &schema(),
            &line(&[("department", "sales"), ("region", "south")])
        )
        .is_err());
        assert!(check_combinations(
            &schema(),
            &line(&[("department", "admin"), ("region", "south")])
        )
        .is_ok());
    }
}

//! A line's dimensions pass only against the schema they cite: the schema is the approved one, every required key is present, and every
//! combination is allowed.

use std::collections::BTreeMap;

use crate::dimensions::combination_constraints::check_combinations;
use crate::dimensions::required_dimensions::check_required;
use crate::dimensions::schema_reference::{DimensionSchema, SchemaRef};
use crate::foundation::errors::LedgerError;

pub fn verify_dimensions(
    cited: &SchemaRef,
    schema: &DimensionSchema,
    given: &BTreeMap<String, String>,
) -> Result<(), LedgerError> {
    if *cited != schema.reference() {
        return Err(LedgerError::UnsupportedVersion(format!(
            "dimension schema {}",
            cited.name
        )));
    }
    check_required(schema, given)?;
    check_combinations(schema, given)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;

    #[test]
    fn dimensions_checked_against_another_schema_are_refused() {
        let schema = schema();
        let mut other = schema.reference();
        other.edition += 1;
        assert!(verify_dimensions(&other, &schema, &BTreeMap::new()).is_err());
    }
}

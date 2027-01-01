//! All the checks a line's dimensions must pass against its schema, in one place: allowed values, how many, combinations and, for a
//! posting, the required ones.

use std::collections::BTreeMap;

use crate::dimensions::assignment::check_assignment;
use crate::dimensions::cardinality::check_cardinality;
use crate::dimensions::combination_constraints::check_combinations;
use crate::dimensions::required_dimensions::check_required;
use crate::dimensions::schema_reference::DimensionSchema;
use crate::foundation::errors::LedgerError;

pub fn check_dimension_set(
    schema: &DimensionSchema,
    given: &BTreeMap<String, String>,
    posting: bool,
) -> Result<(), LedgerError> {
    check_assignment(schema, given)?;
    check_cardinality(schema, given)?;
    check_combinations(schema, given)?;
    if posting {
        check_required(schema, given)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;

    #[test]
    fn a_draft_may_lack_a_required_dimension_and_a_posting_may_not() {
        let region_only = BTreeMap::from([("region".to_owned(), "south".to_owned())]);
        assert!(check_dimension_set(&schema(), &region_only, false).is_ok());
        assert!(check_dimension_set(&schema(), &region_only, true).is_err());
    }
}

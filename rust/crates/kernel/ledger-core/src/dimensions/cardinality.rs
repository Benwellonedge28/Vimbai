//! How many dimensions a line may carry, as its schema declares: at least the fewest, at most the most, and no cap the schema did not set.

use std::collections::BTreeMap;

use crate::dimensions::schema_reference::DimensionSchema;
use crate::foundation::errors::LedgerError;

pub fn check_cardinality(
    schema: &DimensionSchema,
    given: &BTreeMap<String, String>,
) -> Result<(), LedgerError> {
    let count = given.len();
    if count < schema.least || schema.most.is_some_and(|most| count > most) {
        return Err(LedgerError::Unreadable {
            what: "the number of dimensions the schema allows",
            said: count.to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;

    #[test]
    fn a_line_carries_between_the_fewest_and_the_most_the_schema_sets() {
        let line = |n: usize| {
            (0..n)
                .map(|at| (format!("k{at}"), "v".to_owned()))
                .collect::<BTreeMap<_, _>>()
        };
        assert!(check_cardinality(&schema(), &line(0)).is_err());
        assert!(check_cardinality(&schema(), &line(2)).is_ok());
        assert!(check_cardinality(&schema(), &line(3)).is_err());
        let open = DimensionSchema {
            most: None,
            ..schema()
        };
        assert!(check_cardinality(&open, &line(40)).is_ok());
    }
}

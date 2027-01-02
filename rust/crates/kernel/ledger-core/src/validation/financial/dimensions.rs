//! Each line's dimensions checked against the schema edition the entry cites, separately from its amounts: a line can have right figures
//! and wrong dimensions, or the other way round.

use crate::dimensions::schema_reference::{DimensionSchema, SchemaRef};
use crate::dimensions::verification::verify_dimensions;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

/// The first line whose dimensions fail, with why.
pub fn check_line_dimensions(
    entry: &Entry,
    cited: &SchemaRef,
    schema: &DimensionSchema,
) -> Result<(), (usize, LedgerError)> {
    for (at, one) in entry.lines.iter().enumerate() {
        verify_dimensions(cited, schema, &one.dimensions).map_err(|why| (at, why))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::schema_reference::fixture::schema;
    use crate::tests::{entry, line};

    #[test]
    fn a_balanced_entry_can_still_fail_on_its_dimensions() {
        let schema = schema();
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let result = check_line_dimensions(&one, &schema.reference(), &schema);
        let required = schema.keys.values().any(|rule| rule.required);
        assert_eq!(result.is_err(), required);
    }
}

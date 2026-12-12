//! Validate journal quantities without passing through binary floating point.

use std::num::NonZeroUsize;

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use super::scale_validation::require_wire_operand;

pub fn check_journal_amounts(
    payload: &Value,
    digit_budget: NonZeroUsize,
) -> Result<(), StoreError> {
    let lines = payload
        .get("lines")
        .and_then(Value::as_array)
        .ok_or_else(|| refused("protected journals require a line list"))?;
    inspect_journal_amounts(lines, digit_budget, |_| Ok(()), |_| Ok(()))
}

pub(crate) fn inspect_journal_amounts(
    lines: &[Value],
    digit_budget: NonZeroUsize,
    mut check_line: impl FnMut(&Value) -> Result<(), StoreError>,
    mut charge: impl FnMut(&str) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    for line in lines {
        if !line.is_object() {
            return Err(refused("protected journal lines must be objects"));
        }
        check_line(line)?;
        for column in ["debit", "credit"] {
            let encoded;
            let text = match &line[column] {
                Value::Null => continue,
                Value::String(value) => value.as_str(),
                Value::Number(value) if value.is_i64() || value.is_u64() => {
                    encoded = value.to_string();
                    &encoded
                }
                _ => {
                    return Err(refused(
                        "protected amounts require exact integers or decimal text",
                    ))
                }
            };
            charge(text)?;
            require_wire_operand(text, digit_budget)?;
        }
    }
    Ok(())
}

/// Check an existing required monetary field without reformatting or rounding it.
pub(crate) fn check_stored_amount(
    value: &Value,
    digit_budget: NonZeroUsize,
) -> Result<(), StoreError> {
    match value {
        Value::String(value) => require_wire_operand(value, digit_budget),
        Value::Number(value) if value.is_i64() || value.is_u64() => {
            require_wire_operand(&value.to_string(), digit_budget)
        }
        _ => Err(refused(
            "protected stored amounts require exact integers or decimal text",
        )),
    }
}

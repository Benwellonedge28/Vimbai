//! Validate the exact date selector used for historical report authorisation.

use serde_json::Value;
use vimbai_common::dates::{date_of, day_of};
use vimbai_store::{read::refused, StoreError};

pub(crate) fn is_business_date(value: &str) -> bool {
    value.len() == 10 && day_of(value).is_some_and(|day| date_of(day) == value)
}

pub(crate) fn require_dates(parameters: &Value) -> Result<(), StoreError> {
    for key in ["start_date", "end_date", "as_of_date"] {
        if let Some(value) = parameters.get(key) {
            if !value.as_str().is_some_and(is_business_date) {
                return Err(refused("protected report requires valid YYYY-MM-DD dates"));
            }
        }
    }
    let start = parameters.get("start_date").and_then(Value::as_str);
    let end = parameters.get("end_date").and_then(Value::as_str);
    if matches!((start, end), (Some(start), Some(end)) if start > end) {
        return Err(refused("protected report date range is reversed"));
    }
    Ok(())
}

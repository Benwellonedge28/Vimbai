//! Decode and validate policy list and Boolean fields.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

/// A list of words, given as a list or left empty.
pub(crate) fn words(payload: &Value, key: &str) -> Vec<String> {
    match payload.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        Some(Value::String(one)) if !one.is_empty() => vec![one.clone()],
        _ => Vec::new(),
    }
}

pub(crate) fn validate_words(payload: &Value, key: &'static str) -> Result<(), StoreError> {
    match payload.get(key) {
        None => Ok(()),
        Some(Value::Array(items))
            if items
                .iter()
                .all(|item| item.as_str().is_some_and(|word| !word.trim().is_empty())) =>
        {
            Ok(())
        }
        _ => Err(refused(&format!(
            "{key} must be an array of non-empty strings"
        ))),
    }
}

pub(crate) fn validate_flag(payload: &Value, key: &'static str) -> Result<(), StoreError> {
    match payload.get(key) {
        None | Some(Value::Bool(_)) => Ok(()),
        _ => Err(refused(&format!("{key} must be a Boolean"))),
    }
}

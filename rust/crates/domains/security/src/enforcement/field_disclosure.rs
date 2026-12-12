//! Project only the public fields of an authorised record.

use serde_json::{Map, Value};
use vimbai_store::StoreError;

pub(crate) fn fields(record: &Value, allowed: &[&str]) -> Result<Map<String, Value>, StoreError> {
    let object = record
        .as_object()
        .ok_or_else(|| StoreError::Conflict("invalid protected ledger record".into()))?;
    let mut projected = Map::new();
    for &key in allowed {
        if let Some(value) = object.get(key) {
            if value.is_object() || value.is_array() {
                return Err(StoreError::Conflict(
                    "invalid protected ledger field".into(),
                ));
            }
            projected.insert(key.to_owned(), value.clone());
        }
    }
    Ok(projected)
}

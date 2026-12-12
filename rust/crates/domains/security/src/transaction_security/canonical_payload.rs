//! Decode a signed command object without replacing its original signed bytes.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

pub(crate) fn decode_object(signed_bytes: &[u8]) -> Result<Value, StoreError> {
    let invalid = || refused("security.transaction.command_object_required");
    let value: Value = serde_json::from_slice(signed_bytes).map_err(|_| invalid())?;
    if !value.is_object() {
        return Err(invalid());
    }
    Ok(value)
}

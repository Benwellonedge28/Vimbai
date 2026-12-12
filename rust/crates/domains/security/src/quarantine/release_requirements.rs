//! Record replacement lineage without granting the disabled device access.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::recovery::device_requirements;

pub(super) fn optional_replacement<'a>(
    device: &str,
    value: Option<&'a Value>,
) -> Result<Option<&'a str>, StoreError> {
    value
        .map(|value| {
            let replacement = value
                .as_str()
                .ok_or_else(|| refused("invalid replacement device selector"))?;
            device_requirements::require_distinct_registration(device, replacement)?;
            Ok(replacement)
        })
        .transpose()
}

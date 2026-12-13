//! Ensure a provisioned recovery uses a new device identity.

use vimbai_store::{read::refused, StoreError};

use crate::foundation::validation::identifier;

pub(crate) fn require_distinct_registration(
    disabled: &str,
    replacement: &str,
) -> Result<(), StoreError> {
    identifier(replacement).map_err(|error| refused(error.code()))?;
    if replacement == disabled {
        return Err(refused(
            "quarantined device identifiers cannot be reactivated",
        ));
    }
    Ok(())
}

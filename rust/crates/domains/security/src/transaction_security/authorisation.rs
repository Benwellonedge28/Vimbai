//! Select operations implemented by the authoritative replica commit boundary.

use vimbai_store::StoreError;

use crate::offline_security::permissions::scope::JournalOperation;

pub(crate) fn require_confirmable(operation: JournalOperation) -> Result<(), StoreError> {
    if operation != JournalOperation::Post {
        return Err(StoreError::Forbidden(
            "connected offline confirmation requires a manual journal posting".into(),
        ));
    }
    Ok(())
}

//! Validate the operation identifier at the protected API boundary.

use vimbai_store::StoreError;

use crate::transaction_security::replay::idempotency_contract;

/// The transport parses its header, while the replay contract defines its identity.
pub fn protected_operation_key(value: Option<&str>) -> Result<&str, StoreError> {
    idempotency_contract::require_key(value)
}

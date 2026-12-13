//! Classify diagnostic severity for downstream reporting.

use crate::foundation::errors::SecurityError;

pub(super) fn level(error: SecurityError) -> &'static str {
    match error {
        SecurityError::AuthenticationExpired
        | SecurityError::PolicySnapshotChanged
        | SecurityError::OperationChanged => "warning",
        SecurityError::InvalidIdentifier | SecurityError::ScopeMismatch => "error",
    }
}

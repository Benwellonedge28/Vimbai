//! Select public error messages without including authority or resource details.

use crate::foundation::errors::SecurityError;

pub(super) fn public_message(error: SecurityError) -> &'static str {
    match error {
        SecurityError::AuthenticationExpired => "Invalid or expired token",
        SecurityError::InvalidIdentifier | SecurityError::ScopeMismatch => {
            "Book security permission is required"
        }
        SecurityError::PolicySnapshotChanged | SecurityError::OperationChanged => {
            "Security context changed"
        }
    }
}

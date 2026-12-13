//! Give callers a stable recovery action for each context failure.

use crate::foundation::errors::SecurityError;

pub(super) fn action(error: SecurityError) -> &'static str {
    match error {
        SecurityError::InvalidIdentifier | SecurityError::ScopeMismatch => "check_book_access",
        SecurityError::AuthenticationExpired => "authenticate_again",
        SecurityError::PolicySnapshotChanged => "reload_policy_snapshot",
        SecurityError::OperationChanged => "evaluate_operation_again",
    }
}

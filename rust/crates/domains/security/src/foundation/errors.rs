//! Stable errors for scoped security context and binding checks.

use std::{error::Error, fmt};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityError {
    InvalidIdentifier,
    AuthenticationExpired,
    ScopeMismatch,
    PolicySnapshotChanged,
    OperationChanged,
}

impl SecurityError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidIdentifier => "security.invalid_identifier",
            Self::AuthenticationExpired => "security.authentication_expired",
            Self::ScopeMismatch => "security.scope_mismatch",
            Self::PolicySnapshotChanged => "security.policy_snapshot_changed",
            Self::OperationChanged => "security.operation_changed",
        }
    }
}

impl fmt::Display for SecurityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl Error for SecurityError {}

//! How a service says it could not answer. Unavailable, refused and unknown are different facts and stay different all the way to
//! the caller: none of them is ever turned into a zero, an empty list or a guess.

use std::fmt;

use vimbai_ledger_core::foundation::errors::LedgerError;
use vimbai_store::StoreError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceError {
    /// The source could not be read now; asking again later may work.
    Unavailable { source: String, retry: bool },
    /// The request was understood and refused, for a reason the caller can act on.
    Refused(String),
    /// What happened cannot be told: a write may or may not have happened.
    Indeterminate(String),
    /// A reference that names nothing of its kind.
    InvalidReference(String),
    /// A version this build does not know. It is never read as the nearest one it does.
    UnknownVersion(String),
    /// Two results that cannot be compared because they were read at different cuts.
    IncompatibleCut,
    /// Outside the caller's scope. Deliberately says nothing of what is there.
    OutOfScope,
    /// The ledger kernel refused the input.
    Ledger(LedgerError),
}

impl ServiceError {
    /// A short word for the kind, the same whatever the detail, so a caller can branch on it.
    pub fn category(&self) -> &'static str {
        match self {
            Self::Unavailable { .. } => "unavailable",
            Self::Refused(_) => "refused",
            Self::Indeterminate(_) => "indeterminate",
            Self::InvalidReference(_) => "invalid_reference",
            Self::UnknownVersion(_) => "unknown_version",
            Self::IncompatibleCut => "incompatible_cut",
            Self::OutOfScope => "out_of_scope",
            Self::Ledger(_) => "ledger",
        }
    }

    /// Whether asking again with the same request may give another answer.
    pub fn may_retry(&self) -> bool {
        matches!(self, Self::Unavailable { retry: true, .. })
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable { source, .. } => write!(f, "{source} could not be read just now"),
            Self::Refused(why) | Self::Indeterminate(why) => f.write_str(why),
            Self::InvalidReference(said) => write!(f, "{said} names nothing of its kind"),
            Self::UnknownVersion(said) => write!(f, "version {said} is not one this build reads"),
            Self::IncompatibleCut => {
                f.write_str("the two were read at different points and cannot be compared")
            }
            Self::OutOfScope => f.write_str("not found"),
            Self::Ledger(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<LedgerError> for ServiceError {
    fn from(error: LedgerError) -> Self {
        Self::Ledger(error)
    }
}

impl From<StoreError> for ServiceError {
    fn from(error: StoreError) -> Self {
        match error {
            // a record of another Book and one that is not there are one answer, as the store gives them
            StoreError::NotFound | StoreError::Forbidden(_) => Self::OutOfScope,
            StoreError::Graph(why) => Self::Unavailable {
                source: format!("the store ({why})"),
                retry: true,
            },
            StoreError::Invalid(why) | StoreError::BadRequest(why) => Self::Refused(why),
            StoreError::Conflict(why) => Self::Refused(why),
        }
    }
}

impl From<ServiceError> for StoreError {
    fn from(error: ServiceError) -> Self {
        match error {
            ServiceError::OutOfScope => StoreError::NotFound,
            ServiceError::Unavailable { .. } => StoreError::Graph(error.to_string()),
            ServiceError::Indeterminate(_) => StoreError::Conflict(error.to_string()),
            other => StoreError::Invalid(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_and_refused_stay_distinct_without_a_fallback_zero() {
        let unavailable: ServiceError = StoreError::Graph("timed out".into()).into();
        let refused: ServiceError = StoreError::Invalid("no such period".into()).into();
        assert_eq!(unavailable.category(), "unavailable");
        assert_eq!(refused.category(), "refused");
        assert!(unavailable.may_retry());
        assert!(!refused.may_retry());
        assert_ne!(unavailable, refused);
    }
}

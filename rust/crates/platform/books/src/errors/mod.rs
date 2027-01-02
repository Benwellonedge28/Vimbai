//! The ways a Book operation can fail, kept apart. A missing piece of evidence is never read as success, and an answer
//! that cannot be known is never read as committed or aborted.

use std::fmt;

/// Why a Book operation did not produce a qualified result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookError {
    /// The descriptor is missing, malformed or does not name a profile.
    InvalidDescriptor(String),
    /// The profile is not one this engine knows.
    ProfileUnknown(String),
    /// A legacy tier maps to more than one profile, or to none that was approved.
    LegacyMappingAmbiguous(String),
    /// The edition or format is recognised but not supported here.
    UnsupportedEdition(String),
    /// The capability is not available for this Book or deployment.
    CapabilityUnavailable(String),
    /// Evidence the result depends on was not supplied.
    IncompleteEvidence(String),
    /// Whether the operation took effect cannot be told.
    UnknownOutcome(String),
    /// The caller may not act on this Book.
    Unauthorized(String),
    /// The Book changed since the caller read it.
    Conflict(String),
    /// The Book, or this part of it, is read-only.
    ReadOnly(String),
    /// The work asked for is more than its budget.
    BudgetExceeded(String),
}

impl BookError {
    /// The category's stable code, for a caller that answers by kind.
    pub fn code(&self) -> &'static str {
        match self {
            BookError::InvalidDescriptor(_) => "invalid_descriptor",
            BookError::ProfileUnknown(_) => "profile_unknown",
            BookError::LegacyMappingAmbiguous(_) => "legacy_mapping_ambiguous",
            BookError::UnsupportedEdition(_) => "unsupported_edition",
            BookError::CapabilityUnavailable(_) => "capability_unavailable",
            BookError::IncompleteEvidence(_) => "incomplete_evidence",
            BookError::UnknownOutcome(_) => "unknown_outcome",
            BookError::Unauthorized(_) => "unauthorized",
            BookError::Conflict(_) => "conflict",
            BookError::ReadOnly(_) => "read_only",
            BookError::BudgetExceeded(_) => "budget_exceeded",
        }
    }

    /// The sentence a person reads.
    pub fn message(&self) -> &str {
        match self {
            BookError::InvalidDescriptor(said)
            | BookError::ProfileUnknown(said)
            | BookError::LegacyMappingAmbiguous(said)
            | BookError::UnsupportedEdition(said)
            | BookError::CapabilityUnavailable(said)
            | BookError::IncompleteEvidence(said)
            | BookError::UnknownOutcome(said)
            | BookError::Unauthorized(said)
            | BookError::Conflict(said)
            | BookError::ReadOnly(said)
            | BookError::BudgetExceeded(said) => said,
        }
    }
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for BookError {}

impl From<BookError> for vimbai_store::StoreError {
    fn from(error: BookError) -> Self {
        match error {
            BookError::Unauthorized(said) => vimbai_store::StoreError::Forbidden(said),
            BookError::Conflict(said) => vimbai_store::StoreError::Conflict(said),
            BookError::UnknownOutcome(said) => vimbai_store::StoreError::Graph(said),
            other => vimbai_store::StoreError::Invalid(other.message().to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_category_keeps_its_own_code_and_an_unknown_outcome_is_never_a_refusal() {
        let codes: std::collections::BTreeSet<&str> = [
            BookError::InvalidDescriptor(String::new()),
            BookError::ProfileUnknown(String::new()),
            BookError::LegacyMappingAmbiguous(String::new()),
            BookError::UnsupportedEdition(String::new()),
            BookError::CapabilityUnavailable(String::new()),
            BookError::IncompleteEvidence(String::new()),
            BookError::UnknownOutcome(String::new()),
            BookError::Unauthorized(String::new()),
            BookError::Conflict(String::new()),
            BookError::ReadOnly(String::new()),
            BookError::BudgetExceeded(String::new()),
        ]
        .iter()
        .map(BookError::code)
        .collect();
        assert_eq!(codes.len(), 11);
        let unknown: vimbai_store::StoreError = BookError::UnknownOutcome("lost".into()).into();
        assert!(!matches!(unknown, vimbai_store::StoreError::Invalid(_)));
    }
}

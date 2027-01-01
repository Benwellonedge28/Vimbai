//! What a finding saw and what it expected, kept apart.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindingEvidence {
    pub observed: String,
    pub expected: String,
}

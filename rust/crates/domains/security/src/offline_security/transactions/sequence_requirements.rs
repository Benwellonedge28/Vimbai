//! Distinguish a successor, an exact retry and a conflicting offline sequence.

use vimbai_store::{read::refused, StoreError};

use crate::{
    policies::versioning::epoch::validate_revision,
    synchronisation_security::conflict_evidence,
    transaction_security::replay::sequence_policy::{classify, Position},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SequenceAnchor {
    lease_digest: String,
    sequence: u64,
    submission_digest: String,
}

impl SequenceAnchor {
    /// Restore an anchor from the replica's durable, trusted state.
    pub fn from_retained_state(
        lease_digest: String,
        sequence: u64,
        submission_digest: String,
    ) -> Result<Self, StoreError> {
        validate_revision(&lease_digest)?;
        validate_revision(&submission_digest)?;
        if sequence == 0 {
            return Err(refused("offline sequence must be positive"));
        }
        Ok(Self {
            lease_digest,
            sequence,
            submission_digest,
        })
    }

    pub fn lease_digest(&self) -> &str {
        &self.lease_digest
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn submission_digest(&self) -> &str {
        &self.submission_digest
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SequenceOutcome {
    Advance,
    Replay,
}

pub(super) fn verify(
    next: &SequenceAnchor,
    previous: Option<&str>,
    limit: u64,
    retained: Option<&SequenceAnchor>,
) -> Result<SequenceOutcome, StoreError> {
    if next.sequence > limit {
        return Err(conflict_evidence::sequence());
    }
    match classify(next, previous, retained)? {
        Position::Advance => Ok(SequenceOutcome::Advance),
        Position::ExactHead => Ok(SequenceOutcome::Replay),
        Position::Historical => Err(conflict_evidence::sequence()),
    }
}

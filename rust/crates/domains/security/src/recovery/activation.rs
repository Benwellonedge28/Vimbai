//! Admit only a verified, current recovery package to its exact isolated publisher.

use serde_json::{json, Value};
use vimbai_store::{dump::Dump, StoreError};

use super::{
    authorisation::{ApprovedWindow, RECOVERY_APPROVAL_KIND},
    evidence::RecoveryEvidence,
    fail_secure,
    failure_model::RecoveryFailure,
    policy_requirements::PublicationPolicy,
    recovery_policy::PublicationTarget,
    restoration_verification::VerifiedRecovery,
};

pub struct VerifiedActivation {
    recovery: VerifiedRecovery,
    destination: PublicationTarget,
    approval: Option<ApprovedWindow>,
}

pub fn approval_candidate(
    recovery: &VerifiedRecovery,
    destination: &PublicationTarget,
) -> Result<Value, StoreError> {
    RecoveryEvidence::verified(recovery)?;
    Ok(json!({
        "kind": RECOVERY_APPROVAL_KIND,
        "book_id": recovery.manifest.book_id(),
        "organisation_id": recovery.manifest.organisation_id(),
        "archive_id": recovery.manifest.archive_id(),
        "dump_sha256": recovery.manifest.dump_sha256(),
        "retained_checkpoint": recovery.checkpoint_digest,
        "provider": destination.provider(),
        "destination_sha256": destination.digest(),
    }))
}

impl VerifiedActivation {
    pub fn prepare(
        recovery: VerifiedRecovery,
        destination: PublicationTarget,
        policy: PublicationPolicy<'_>,
    ) -> Result<Self, StoreError> {
        let now = RecoveryEvidence::verification_time(&recovery)?;
        let approval = policy.admit(&recovery, &destination, now)?;
        Ok(Self {
            recovery,
            destination,
            approval,
        })
    }

    pub fn require_destination(&self, destination: &PublicationTarget) -> Result<(), StoreError> {
        if &self.destination != destination {
            return Err(RecoveryFailure::UnauthorisedPublication.error());
        }
        self.require_current()
    }

    pub fn require_current(&self) -> Result<(), StoreError> {
        let now = RecoveryEvidence::verification_time(&self.recovery)?;
        if self
            .approval
            .as_ref()
            .is_some_and(|window| now < window.issued_at || now >= window.expires_at)
        {
            return Err(RecoveryFailure::AuthorityExpired.error());
        }
        Ok(())
    }

    pub fn dump(&self) -> &Dump {
        &self.recovery.dump
    }

    pub fn require_readback(&self, actual: &Dump) -> Result<(), StoreError> {
        fail_secure::require_intact_readback(self.dump(), actual)
    }

    /// The publisher durably stages this receipt before exposing the isolated data.
    pub fn publication_evidence(&self) -> Result<RecoveryEvidence, StoreError> {
        self.require_current()?;
        RecoveryEvidence::published(&self.recovery, &self.destination, self.approval.is_some())
    }
}

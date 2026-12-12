//! Record the result of a recovery without copying confidential journal content.

use serde::Serialize;
use vimbai_store::StoreError;

use crate::verification::transaction_verification::LedgerPrefix;

use super::{
    failure_model::RecoveryFailure, recovery_policy::PublicationTarget,
    restoration_verification::VerifiedRecovery,
};

#[derive(Serialize)]
pub struct RecoveryEvidence {
    stage: &'static str,
    archive_id: String,
    dump_sha256: String,
    retained_checkpoint: String,
    prefix: LedgerPrefix,
    recovered_records: usize,
    recovered_edges: usize,
    verified_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    destination: Option<PublicationTarget>,
    #[serde(skip_serializing_if = "Option::is_none")]
    independent_approval: Option<bool>,
}

impl RecoveryEvidence {
    pub(super) fn verification_time(recovery: &VerifiedRecovery) -> Result<u64, StoreError> {
        let now = vimbai_common::clock::unix_seconds()
            .ok_or_else(|| StoreError::Graph("ledger recovery clock unavailable".into()))?;
        if now < recovery.checkpoint_issued_at || now >= recovery.checkpoint_expires_at {
            return Err(RecoveryFailure::AuthorityExpired.error());
        }
        Ok(now)
    }

    fn for_recovery(recovery: &VerifiedRecovery, stage: &'static str) -> Result<Self, StoreError> {
        let now = Self::verification_time(recovery)?;
        Ok(Self {
            stage,
            archive_id: recovery.manifest.archive_id().to_owned(),
            dump_sha256: recovery.manifest.dump_sha256().to_owned(),
            retained_checkpoint: recovery.checkpoint_digest.clone(),
            prefix: recovery.manifest.prefix().clone(),
            recovered_records: recovery.dump.records.len(),
            recovered_edges: recovery.dump.edges.len(),
            verified_at: now,
            destination: None,
            independent_approval: None,
        })
    }

    pub(super) fn published(
        recovery: &VerifiedRecovery,
        destination: &PublicationTarget,
        independent_approval: bool,
    ) -> Result<Self, StoreError> {
        let mut evidence = Self::for_recovery(recovery, "isolated-recovery")?;
        evidence.destination = Some(destination.clone());
        evidence.independent_approval = Some(independent_approval);
        Ok(evidence)
    }

    pub fn verified(recovery: &VerifiedRecovery) -> Result<Self, StoreError> {
        Self::for_recovery(recovery, "verified")
    }
}

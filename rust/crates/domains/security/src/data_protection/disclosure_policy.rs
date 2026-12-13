//! Control whether recovery identifiers and approval candidates can leave the operator process.

use serde::Deserialize;
use vimbai_store::StoreError;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceDisclosure {
    Summary,
    ScopedEvidence,
}

impl EvidenceDisclosure {
    pub(super) fn require_candidate(self) -> Result<(), StoreError> {
        if matches!(self, Self::Summary) {
            return Err(StoreError::Forbidden(
                "security.recovery.approval_candidate_disclosure_forbidden".into(),
            ));
        }
        Ok(())
    }
}

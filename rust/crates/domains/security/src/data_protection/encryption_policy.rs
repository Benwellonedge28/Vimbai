//! Require declared destination encryption appropriate to the output.

use serde::Deserialize;
use vimbai_store::StoreError;

use super::classification_policy::RecoveryOutput;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DestinationProtection {
    AuthenticatedArchive,
    EncryptedStorage,
}

pub(super) fn require_protection(
    output: RecoveryOutput,
    destination: DestinationProtection,
) -> Result<(), StoreError> {
    use DestinationProtection::*;
    use RecoveryOutput::*;
    match (output, destination) {
        (SealedArchive, AuthenticatedArchive)
        | (LedgerRecords | ApprovalCandidate, EncryptedStorage) => Ok(()),
        _ => Err(StoreError::Forbidden(
            "security.recovery.destination_protection_mismatch".into(),
        )),
    }
}

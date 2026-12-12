//! Select the signature algorithm allowed for each document purpose.

use super::{algorithm_versions::SignatureAlgorithm, domain_separation::DocumentPurpose};

pub const fn required_signature(purpose: DocumentPurpose) -> SignatureAlgorithm {
    match purpose {
        DocumentPurpose::BookPublication
        | DocumentPurpose::IncidentAttestation
        | DocumentPurpose::ControlObservation
        | DocumentPurpose::ControlException
        | DocumentPurpose::BookAuthorityLifecycleApproval
        | DocumentPurpose::JournalApproval
        | DocumentPurpose::ApprovalReceipt
        | DocumentPurpose::DelegationOperationProof
        | DocumentPurpose::DelegationGrant
        | DocumentPurpose::OfflineLease
        | DocumentPurpose::OfflineJournalSubmission
        | DocumentPurpose::OfflineJournalReceipt
        | DocumentPurpose::LedgerCheckpoint
        | DocumentPurpose::LedgerRecoveryApproval
        | DocumentPurpose::BackupKeyCustodyGrant
        | DocumentPurpose::BookAuthorityCheckpoint => {
            SignatureAlgorithm::Es256V1
        }
    }
}

//! Bind a signed document to exactly one security operation.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentPurpose {
    BookPublication,
    IncidentAttestation,
    ControlObservation,
    ControlException,
    BookAuthorityLifecycleApproval,
    ApprovalReceipt,
    JournalApproval,
    BookAuthorityCheckpoint,
    LedgerCheckpoint,
    LedgerRecoveryApproval,
    BackupKeyCustodyGrant,
    DelegationGrant,
    DelegationOperationProof,
    OfflineLease,
    OfflineJournalSubmission,
    OfflineJournalReceipt,
}

impl DocumentPurpose {
    pub const fn kind(self) -> &'static str {
        match self {
            Self::BookPublication => "vimbai.book-protection-authority.v1",
            Self::IncidentAttestation => "vimbai.incident-evidence.v1",
            Self::ControlObservation => "vimbai.security-control-observation.v1",
            Self::ControlException => "vimbai.security-control-exception.v1",
            Self::BookAuthorityLifecycleApproval => "vimbai.book-authority-lifecycle-approval.v1",
            Self::ApprovalReceipt => "vimbai.book-policy-approval.v1",
            Self::JournalApproval => "vimbai.journal-approval.v1",
            Self::BookAuthorityCheckpoint => "vimbai.book-authority-checkpoint.v1",
            Self::LedgerCheckpoint => "vimbai.ledger-checkpoint.v1",
            Self::LedgerRecoveryApproval => "vimbai.ledger-recovery-approval.v1",
            Self::BackupKeyCustodyGrant => "vimbai.backup-key-custody-grant.v1",
            Self::DelegationGrant => "vimbai.security-delegation-grant.v1",
            Self::DelegationOperationProof => "vimbai.security-delegation-proof.v1",
            Self::OfflineLease => "vimbai.offline-journal-lease.v1",
            Self::OfflineJournalSubmission => "vimbai.offline-journal-submission.v1",
            Self::OfflineJournalReceipt => "vimbai.offline-journal-receipt.v1",
        }
    }
}

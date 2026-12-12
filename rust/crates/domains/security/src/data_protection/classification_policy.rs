//! Classify recovery data by the operation that produces it.

use crate::recovery::degraded_operation::RecoveryOperation;

#[derive(Clone, Copy)]
pub(super) enum RecoveryOutput {
    SealedArchive,
    LedgerRecords,
    VerificationEvidence,
    ApprovalCandidate,
}

pub(super) fn for_operation(operation: RecoveryOperation) -> RecoveryOutput {
    use RecoveryOperation::*;
    match operation {
        Seal => RecoveryOutput::SealedArchive,
        RestoreSqlite | RestorePostgres => RecoveryOutput::LedgerRecords,
        Verify => RecoveryOutput::VerificationEvidence,
        PlanSqlite | PlanPostgres => RecoveryOutput::ApprovalCandidate,
    }
}

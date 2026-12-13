//! Stable indicator identifiers, ordered by their declaration for report serialization.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Indicator {
    IndeterminateEvaluation,
    NewlyPermittedAccess,
    PrivilegedAccessExpanded,
    FinancialMutationExpanded,
    ApprovalRemoved,
    StepUpRemoved,
    WarningRemoved,
    NewlyPermittedWithoutMfa,
    NewlyPermittedWithoutDeviceEvidence,
    LocalAuthenticationAccessExpanded,
}

//! Assign review urgency from individually disclosed indicators.

use super::{Indicator, Severity};

pub(super) fn severity(indicator: Indicator) -> Severity {
    match indicator {
        Indicator::IndeterminateEvaluation => Severity::EvaluationIncomplete,
        Indicator::PrivilegedAccessExpanded
        | Indicator::FinancialMutationExpanded
        | Indicator::ApprovalRemoved
        | Indicator::StepUpRemoved => Severity::PriorityReview,
        Indicator::NewlyPermittedAccess
        | Indicator::WarningRemoved
        | Indicator::NewlyPermittedWithoutMfa
        | Indicator::NewlyPermittedWithoutDeviceEvidence
        | Indicator::LocalAuthenticationAccessExpanded => Severity::Review,
    }
}

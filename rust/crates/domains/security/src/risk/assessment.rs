//! Compose deterministic findings without affecting either policy decision.

use crate::{
    context::builder::SecurityContext,
    evaluation::{DecisionOutcome, ProtectedRequest},
};

use super::{
    access_anomalies, device_risk, explainability, identity_risk, offline_risk,
    policy_binding::Change, privilege_anomalies, transaction_risk, Assessment, Indicator, Severity,
};

pub(crate) fn compare(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    before: &DecisionOutcome,
    after: &DecisionOutcome,
) -> Assessment {
    let mut indicators = Vec::new();
    if let Some(change) = Change::new(before, after) {
        access_anomalies::find(&change, &mut indicators);
        transaction_risk::find(&change, &request.permission, &mut indicators);
        indicators.extend(privilege_anomalies::find(&change, &request.permission));
        indicators.extend(identity_risk::find(&change, context));
        indicators.extend(device_risk::find(&change, context));
        indicators.extend(offline_risk::find(&change, context));
        indicators.sort_unstable();
    } else {
        indicators.push(Indicator::IndeterminateEvaluation);
    }
    let severity = indicators
        .iter()
        .copied()
        .map(explainability::severity)
        .max()
        .unwrap_or(Severity::NoFinding);
    Assessment {
        severity,
        indicators,
    }
}

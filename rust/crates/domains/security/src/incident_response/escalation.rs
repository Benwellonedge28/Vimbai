//! Classify how an unresolved incident needs to be escalated.

use serde::Serialize;

use super::{Incident, Phase, Severity};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Escalation {
    OnCall,
    IncidentCommand,
    IndependentReview,
    None,
}

pub fn required(incident: &Incident) -> Escalation {
    match (incident.phase(), incident.severity()) {
        (Phase::Closed, _) => Escalation::None,
        (Phase::Recovered, _) => Escalation::IndependentReview,
        (_, Severity::Critical) => Escalation::IncidentCommand,
        (_, Severity::High) => Escalation::OnCall,
    }
}

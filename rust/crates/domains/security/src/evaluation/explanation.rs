//! Render the established simulation explanation without echoed assertions.

use crate::access_evidence::reason_codes::SimulationReason;

pub(super) fn render(reasons: &[SimulationReason]) -> String {
    if reasons.is_empty() {
        "Access granted".to_owned()
    } else {
        reasons
            .iter()
            .copied()
            .map(SimulationReason::message)
            .collect::<Vec<_>>()
            .join("; ")
    }
}

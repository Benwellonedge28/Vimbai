//! Stable refusal reason for a resource without any applicable rule.

use crate::access_evidence::reason_codes::SimulationReason;

pub(super) const NO_POLICY: SimulationReason = SimulationReason::NoPolicy;

//! Conditions for Book policy simulation and composed access checks.

pub(super) mod authentication_assurance;
pub(super) mod classification;
pub(super) mod device_assurance;
pub(super) mod network_restrictions;
pub(super) mod resource_scope;
pub(super) mod temporal;

use serde_json::Value;
use vimbai_store::{read::text, StoreError};

use super::request::SimulationFacts;
use crate::{
    access_evidence::reason_codes::SimulationReason,
    policies::validation::{validate_flag, validate_words, words},
};

pub(super) fn refusals(
    facts: &SimulationFacts,
    policy: &Value,
    strict: bool,
) -> Result<Vec<SimulationReason>, StoreError> {
    let required = words(policy, "required_roles");
    let floor = text(policy, "required_clearance");
    if strict {
        validate_words(policy, "required_roles")?;
        validate_words(policy, "ip_whitelist")?;
        validate_flag(policy, "mfa_required")?;
    }
    let ip_ok = network_restrictions::allows(policy, &facts.source_ip, strict)?;
    let clearance_ok = classification::meets_floor(&facts.clearance, &floor, strict)?;
    let mut reasons = Vec::new();
    if !required.is_empty() && !required.iter().any(|role| facts.roles.contains(role)) {
        reasons.push(SimulationReason::RequiredRoleMissing);
    }
    if !clearance_ok {
        reasons.push(SimulationReason::ClearanceInsufficient);
    }
    if !authentication_assurance::meets_mfa_requirement(policy, facts.mfa) {
        reasons.push(SimulationReason::MfaRequired);
    }
    if !ip_ok {
        reasons.push(SimulationReason::AddressOutsidePolicy);
    }
    Ok(reasons)
}

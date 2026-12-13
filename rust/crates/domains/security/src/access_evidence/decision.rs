//! Decode the sealed result as simulation evidence only.

use serde_json::Value;
use vimbai_store::StoreError;

use super::{context_digest::damaged, reason_codes::SimulationReason};

pub(super) fn outcome(record: &Value) -> Result<(bool, Vec<SimulationReason>), StoreError> {
    if record["evaluation_mode"] != "simulation"
        || !matches!(
            record["policy_model"].as_str(),
            Some("legacy" | "all_applicable")
        )
    {
        return Err(damaged());
    }
    let granted = record["granted"].as_bool().ok_or_else(damaged)?;
    let reasons: Vec<SimulationReason> =
        serde_json::from_value(record["reason_codes"].clone()).map_err(|_| damaged())?;
    // Only the simulation reason vocabulary can appear, once per reason.
    if reasons.len() > 5
        || granted != reasons.is_empty()
        || reasons
            .iter()
            .enumerate()
            .any(|(i, reason)| reasons[..i].contains(reason))
    {
        return Err(damaged());
    }
    Ok((granted, reasons))
}

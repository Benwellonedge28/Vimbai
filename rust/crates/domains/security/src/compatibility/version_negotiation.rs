//! Select one of the published simulation contracts.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SimulationModel {
    HistoricalFirstMatch,
    AllApplicable,
}

impl SimulationModel {
    pub fn from_request(request: &Value) -> Result<Self, StoreError> {
        match request.get("policy_model") {
            None | Some(Value::Null) => Ok(Self::HistoricalFirstMatch),
            Some(Value::String(model)) if model == "legacy" => Ok(Self::HistoricalFirstMatch),
            Some(Value::String(model)) if model == "all_applicable" => Ok(Self::AllApplicable),
            _ => Err(refused("unknown policy simulation model")),
        }
    }
}

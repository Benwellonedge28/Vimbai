//! Parse the exact executor-supplied device quarantine selector.

use serde_json::{json, Value};
use vimbai_store::{device_quarantine::DeviceQuarantineReason, read::refused, StoreError};

use crate::foundation::validation::identifier;

use super::{model, release_requirements};

pub(super) struct Selection<'a> {
    pub device: &'a str,
    pub replacement: Option<&'a str>,
    pub reason: DeviceQuarantineReason,
}

impl<'a> Selection<'a> {
    pub fn from_payload(payload: &'a Value) -> Result<Self, StoreError> {
        let fields = payload
            .as_object()
            .ok_or_else(|| refused("device quarantine requires an object"))?;
        if fields.keys().any(|key| {
            !matches!(
                key.as_str(),
                "device_id" | "reason" | "replacement_device_id"
            )
        }) {
            return Err(refused("invalid device quarantine field"));
        }
        let device = payload["device_id"]
            .as_str()
            .ok_or_else(|| refused("a device identifier is required"))?;
        identifier(device).map_err(|error| refused(error.code()))?;
        let replacement = release_requirements::optional_replacement(
            device,
            fields.get("replacement_device_id"),
        )?;
        let reason = model::reason(payload["reason"].as_str().unwrap_or_default())?;
        Ok(Self {
            device,
            replacement,
            reason,
        })
    }

    pub fn attributes(&self) -> serde_json::Map<String, Value> {
        serde_json::Map::from_iter([
            ("device_id".into(), json!(self.device)),
            ("reason".into(), json!(self.reason.code())),
            ("replacement_device_id".into(), json!(self.replacement)),
        ])
    }
}

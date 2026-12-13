//! Map trusted quarantine reason codes without accepting free-form incident data.

use vimbai_store::{device_quarantine::DeviceQuarantineReason, read::refused, StoreError};

pub(super) fn reason(code: &str) -> Result<DeviceQuarantineReason, StoreError> {
    match code {
        "device_compromised" => Ok(DeviceQuarantineReason::Compromised),
        "device_lost" => Ok(DeviceQuarantineReason::Lost),
        "device_recovery_isolation" => Ok(DeviceQuarantineReason::Recovered),
        _ => Err(refused("unknown device quarantine reason")),
    }
}

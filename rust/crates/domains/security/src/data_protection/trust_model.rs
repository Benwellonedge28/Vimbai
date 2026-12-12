//! Define which declared endpoint can decrypt a protected recovery archive.

use serde::Deserialize;
use vimbai_store::StoreError;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustModel {
    LocalOnly,
    CustomerControlledEndToEnd,
    SelfHosted,
    Managed,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessingEndpoint {
    LocalDevice,
    CustomerEndpoint,
    CustomerInfrastructure,
    ManagedProcessor,
}

pub(super) fn require_decryption(
    model: TrustModel,
    endpoint: ProcessingEndpoint,
) -> Result<(), StoreError> {
    use ProcessingEndpoint::*;
    use TrustModel::*;
    match (model, endpoint) {
        (LocalOnly, LocalDevice)
        | (CustomerControlledEndToEnd, LocalDevice | CustomerEndpoint)
        | (SelfHosted, CustomerInfrastructure)
        | (Managed, ManagedProcessor) => Ok(()),
        _ => Err(StoreError::Forbidden(
            "security.recovery.endpoint_may_not_decrypt".into(),
        )),
    }
}

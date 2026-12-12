//! Keep offline issuer, replica and authoritative receipt signing roles distinct.

use vimbai_store::StoreError;

use crate::key_policy::device_keys::OfflineVerificationKey;

pub fn require_separate_replica_keys(
    issuer: &OfflineVerificationKey,
    device: &OfflineVerificationKey,
    receipt: Option<&OfflineVerificationKey>,
) -> Result<(), StoreError> {
    if issuer.id() == device.id()
        || receipt.is_some_and(|receipt| receipt.id() == issuer.id() || receipt.id() == device.id())
    {
        return Err(StoreError::Forbidden(
            "offline issuer, device and receipt require separate verification keys".into(),
        ));
    }
    Ok(())
}

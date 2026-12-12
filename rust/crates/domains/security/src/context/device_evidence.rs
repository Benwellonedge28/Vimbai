//! Device registration identity obtained from a verified device provider.

use crate::foundation::{errors::SecurityError, validation::identifier};

#[derive(Clone, Eq, PartialEq)]
pub struct DeviceEvidence(String);

impl DeviceEvidence {
    /// Call after the device provider verifies the registration and its proof of possession.
    pub fn from_verified_registration(id: String) -> Result<Self, SecurityError> {
        identifier(&id)?;
        Ok(Self(id))
    }

    pub fn device_id(&self) -> &str {
        &self.0
    }
}

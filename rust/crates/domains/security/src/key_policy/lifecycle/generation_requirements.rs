//! Validate a publication interval before a public key is configured.

use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyLifetime {
    pub not_before: u64,
    pub publish_until: u64,
    pub verify_until: u64,
}

impl KeyLifetime {
    pub(crate) fn validate(self) -> Result<(), StoreError> {
        if self.not_before >= self.publish_until || self.publish_until > self.verify_until {
            return Err(refused("invalid security key lifetime"));
        }
        Ok(())
    }
}

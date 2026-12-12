//! Hold a Book-specific master key received from a trusted storage key provider.

use p256::elliptic_curve::zeroize::Zeroizing;
use vimbai_store::{read::refused, StoreError};

use crate::{foundation::validation::identifier, key_policy::security_domains::KeyDomain};

pub struct BookStorageKey {
    pub(super) master: Zeroizing<[u8; 32]>,
    pub(super) key_id: String,
    domain: KeyDomain,
}

impl BookStorageKey {
    pub fn from_provider(
        domain: KeyDomain,
        key_id: String,
        master: Zeroizing<[u8; 32]>,
    ) -> Result<Self, StoreError> {
        identifier(&key_id).map_err(|_| refused("invalid security storage key identity"))?;
        Ok(Self {
            master,
            key_id,
            domain,
        })
    }

    pub(super) fn require_domain(&self, domain: &KeyDomain) -> Result<(), StoreError> {
        if &self.domain != domain {
            return Err(StoreError::Forbidden(
                "security record key is outside the Book domain".into(),
            ));
        }
        Ok(())
    }
}

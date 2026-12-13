//! Open a separate Book backup key through a trusted provider.

use std::io::Read;

use p256::elliptic_curve::zeroize::Zeroizing;
use vimbai_store::{read::refused, StoreError};

use crate::{
    data_protection::memory::zeroisation_requirements::read_exact_key,
    foundation::validation::identifier, key_policy::security_domains::KeyDomain,
};

pub struct BookBackupKey {
    pub(super) domain: KeyDomain,
    pub(super) id: String,
    pub(super) material: Zeroizing<[u8; 32]>,
}

impl BookBackupKey {
    pub fn from_provider(
        domain: KeyDomain,
        id: String,
        reader: impl Read,
    ) -> Result<Self, StoreError> {
        identifier(&id).map_err(|error| refused(error.code()))?;
        let material =
            read_exact_key(reader).map_err(|_| refused("invalid Book backup key material"))?;
        Ok(Self {
            domain,
            id,
            material,
        })
    }

    pub fn domain(&self) -> &KeyDomain {
        &self.domain
    }
}

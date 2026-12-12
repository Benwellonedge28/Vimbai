//! Require an exact authenticated encryption suite and reject downgrades.

use vimbai_store::{read::refused, StoreError};

pub(crate) const STORAGE_SUITE: &str = "AES-256-GCM/HKDF-SHA256.v1";

pub(crate) fn require_storage_suite(algorithm: &str) -> Result<(), StoreError> {
    if algorithm != STORAGE_SUITE {
        return Err(refused("unsupported security record encryption suite"));
    }
    Ok(())
}

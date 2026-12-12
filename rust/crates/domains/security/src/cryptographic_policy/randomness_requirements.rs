//! Obtain fresh cryptographic material through the operating-system provider.

use ring::rand::{SecureRandom, SystemRandom};
use vimbai_store::StoreError;

pub(crate) fn record_salt() -> Result<[u8; 32], StoreError> {
    let mut salt = [0; 32];
    SystemRandom::new()
        .fill(&mut salt)
        .map_err(|_| StoreError::Graph("secure storage randomness unavailable".into()))?;
    Ok(salt)
}

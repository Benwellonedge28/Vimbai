//! Load an exact-length Book storage key from a trusted provider.

use std::io::Read;
use vimbai_store::{read::refused, StoreError};

use crate::{
    data_protection::{
        memory::zeroisation_requirements::read_exact_key,
        storage::encryption_requirements::BookStorageKey,
    },
    key_policy::security_domains::KeyDomain,
};

pub fn import_book_storage_key(
    domain: KeyDomain,
    key_id: String,
    input: impl Read,
) -> Result<BookStorageKey, StoreError> {
    let material =
        read_exact_key(input).map_err(|_| refused("Book storage key could not be read exactly"))?;
    BookStorageKey::from_provider(domain, key_id, material)
}

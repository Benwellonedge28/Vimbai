//! Load a Book backup key from the operator-controlled file provider.

use std::fs::File;
use vimbai_store::StoreError;

use crate::data_protection::{
    backup::encryption_requirements::BookBackupKey, memory::secret_exposure_policy,
};

use super::security_domains::KeyDomain;

pub fn import_book_backup_key(
    domain: KeyDomain,
    id: String,
    file: File,
) -> Result<BookBackupKey, StoreError> {
    secret_exposure_policy::require_private_key_file(&file)?;
    BookBackupKey::from_provider(domain, id, file)
}

/// Open the private provider only after rechecking the scoped custody permit.
pub fn import_book_backup_key_authorised(
    domain: KeyDomain,
    id: String,
    permit: &super::recovery::authorisation::AuthorisedRead,
    open: impl FnOnce() -> Result<File, StoreError>,
) -> Result<BookBackupKey, StoreError> {
    let now = vimbai_common::clock::unix_seconds()
        .ok_or_else(|| StoreError::Graph("security custody clock unavailable".into()))?;
    permit.require_current(&domain, &id, now)?;
    import_book_backup_key(domain, id, open()?)
}

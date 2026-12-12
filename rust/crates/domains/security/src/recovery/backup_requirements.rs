//! Establish the scope and resource budget of an operator's ledger recovery request.

use std::num::NonZeroUsize;

use vimbai_store::{read::refused, StoreError};

use crate::{foundation::validation::identifier, key_policy::security_domains::KeyDomain};

pub struct RecoveryLimits {
    pub document_bytes: NonZeroUsize,
    pub records: NonZeroUsize,
    pub decimal_digits: NonZeroUsize,
}

pub(crate) fn require_archive_identity(domain: &KeyDomain, id: &str) -> Result<(), StoreError> {
    identifier(domain.book_id()).map_err(|error| refused(error.code()))?;
    identifier(id).map_err(|error| refused(error.code()))
}

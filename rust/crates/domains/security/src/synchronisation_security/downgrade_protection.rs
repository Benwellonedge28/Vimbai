//! Verify the configured protocol and cryptographic scheme before signature processing.

use std::num::NonZeroUsize;

use serde_json::Value;
use vimbai_store::StoreError;

use crate::{
    cryptographic_policy::{domain_separation::DocumentPurpose, downgrade_protection},
    transaction_security::envelope,
};

pub(crate) fn parse(
    raw: &str,
    limit: NonZeroUsize,
    purpose: DocumentPurpose,
) -> Result<Value, StoreError> {
    let envelope = envelope::parse(raw, limit)?;
    downgrade_protection::require_expected(&envelope, purpose)?;
    Ok(envelope)
}

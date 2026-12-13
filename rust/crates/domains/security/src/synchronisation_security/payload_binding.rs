//! Recover the signed journal input for ordinary authoritative validation.

use serde_json::Value;
use vimbai_store::StoreError;

use crate::{
    offline_security::transactions::commit_requirements::RevalidatedJournal,
    transaction_security::canonical_payload,
};

pub(crate) fn posting_input(
    revalidated: &RevalidatedJournal<'_>,
    now: u64,
) -> Result<Value, StoreError> {
    let bytes = revalidated.journal().command().as_bytes();
    revalidated.require_input(bytes, now)?;
    canonical_payload::decode_object(bytes)
}

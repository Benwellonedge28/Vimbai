//! Export minimal checkpoint input from a complete, authorised journal walk.

use serde_json::{json, Value};
use vimbai_store::{read::field, StoreError};

use crate::{
    context::builder::SecurityContext,
    verification::{
        evidence_verification::LEDGER_CHECKPOINT_KIND, invariants,
        transaction_verification::LedgerPrefix,
    },
};

pub fn checkpoint_candidate(
    context: &SecurityContext,
    report: &Value,
    entries_captured: usize,
) -> Result<Value, StoreError> {
    if !invariants::verification_complete(report, entries_captured)?
        || report["valid"].as_bool() != Some(true)
    {
        return Err(StoreError::Conflict(
            "ledger checkpoint requires a complete valid journal walk".into(),
        ));
    }
    let entries = u64::try_from(entries_captured)
        .map_err(|_| StoreError::Conflict("journal snapshot count cannot be encoded".into()))?;
    let prefix = LedgerPrefix::from_verified_walk(entries, field(report, "head_hash").to_owned())?;
    Ok(json!({
        "kind": LEDGER_CHECKPOINT_KIND,
        "book_id": context.scope().book_id,
        "organisation_id": context.organisation().id(),
        "prefix": prefix,
    }))
}

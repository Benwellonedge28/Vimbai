//! Independent review requires an identified actor distinct from the proposer.

use vimbai_store::StoreError;

pub(super) fn require_distinct(proposer: &str, reviewer: &str) -> Result<(), StoreError> {
    if proposer.is_empty() || reviewer.is_empty() || proposer == reviewer {
        return Err(StoreError::Forbidden(
            "a different administrator must approve the proposal".into(),
        ));
    }
    Ok(())
}

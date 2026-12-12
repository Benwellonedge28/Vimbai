//! Bound the cumulative encoded amounts admitted to arbitrary-precision parsing.

use vimbai_store::StoreError;

use super::exhaustion;

pub(super) fn charge(remaining: &mut usize, bytes: usize) -> Result<(), StoreError> {
    *remaining = remaining
        .checked_sub(bytes)
        .ok_or_else(exhaustion::memory_budget)?;
    Ok(())
}

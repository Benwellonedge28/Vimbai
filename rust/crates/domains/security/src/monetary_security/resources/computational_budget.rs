//! Charge line visits and decimal bytes against one shared work allowance.

use vimbai_store::StoreError;

use super::exhaustion;

pub(super) fn charge(remaining: &mut usize, work: usize) -> Result<(), StoreError> {
    *remaining = remaining
        .checked_sub(work)
        .ok_or_else(exhaustion::work_budget)?;
    Ok(())
}

//! Refuse ambiguous or inverted trusted-clock intervals.

use vimbai_store::{read::refused, StoreError};

pub(super) fn validate_window(
    earliest: u64,
    latest: u64,
    max_uncertainty: u64,
) -> Result<(), StoreError> {
    if latest
        .checked_sub(earliest)
        .is_none_or(|width| width > max_uncertainty)
    {
        return Err(refused("offline clock uncertainty exceeds policy"));
    }
    Ok(())
}

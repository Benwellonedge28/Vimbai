//! Refuse operations when the conservative clock bound rewinds.

use vimbai_store::StoreError;

#[derive(Clone, Copy)]
pub struct ClockAnchor(u64);

impl ClockAnchor {
    pub fn from_retained_bound(earliest_unix_seconds: u64) -> Self {
        Self(earliest_unix_seconds)
    }

    pub fn earliest(self) -> u64 {
        self.0
    }
}

pub(super) fn require_no_rollback(earliest: u64, retained: ClockAnchor) -> Result<(), StoreError> {
    if earliest < retained.earliest() {
        return Err(StoreError::Conflict(
            "offline clock moved behind its retained anchor".into(),
        ));
    }
    Ok(())
}

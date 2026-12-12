//! Evaluate age using only the archive's authenticated seal time.

use std::num::NonZeroU64;

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveRetention {
    pub earliest_seal: Option<u64>,
    pub maximum_age_seconds: NonZeroU64,
}

impl ArchiveRetention {
    pub fn require_current(self, sealed_at: Option<u64>, now: u64) -> Result<(), StoreError> {
        let invalid = || refused("security.recovery.archive_outside_retention");
        let sealed_at = sealed_at.filter(|time| *time > 0).ok_or_else(invalid)?;
        let age = now.checked_sub(sealed_at).ok_or_else(invalid)?;
        if age > self.maximum_age_seconds.get()
            || self
                .earliest_seal
                .is_some_and(|minimum| sealed_at < minimum)
        {
            return Err(invalid());
        }
        Ok(())
    }
}

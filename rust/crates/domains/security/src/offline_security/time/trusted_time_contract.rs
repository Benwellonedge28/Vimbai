//! Carry a host-verified clock window with an explicit durable lower bound.

use vimbai_store::StoreError;

use super::{
    clock_rollback::{self, ClockAnchor},
    uncertainty,
};

#[derive(Clone, Copy)]
pub struct TrustedTimeWindow {
    earliest: u64,
    latest: u64,
}

impl TrustedTimeWindow {
    /// A platform-supplied observation. Neither bound may come from the transaction payload.
    pub fn from_provider(
        earliest: u64,
        latest: u64,
        max_uncertainty: u64,
        retained: ClockAnchor,
    ) -> Result<Self, StoreError> {
        uncertainty::validate_window(earliest, latest, max_uncertainty)?;
        clock_rollback::require_no_rollback(earliest, retained)?;
        Ok(Self { earliest, latest })
    }

    pub fn earliest(self) -> u64 {
        self.earliest
    }
    pub fn latest(self) -> u64 {
        self.latest
    }
    pub fn next_anchor(self) -> ClockAnchor {
        ClockAnchor::from_retained_bound(self.earliest)
    }
}

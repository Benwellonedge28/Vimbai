//! Apply an exclusive expiry to the entire trusted clock interval.

use vimbai_store::{read::refused, StoreError};

use crate::offline_security::time::trusted_time_contract::TrustedTimeWindow;

#[derive(Clone, Copy)]
pub struct DelegationWindow {
    starts_at: u64,
    expires_at: u64,
}

impl DelegationWindow {
    pub fn new(starts_at: u64, expires_at: u64) -> Result<Self, StoreError> {
        if starts_at >= expires_at {
            return Err(refused("invalid delegation validity window"));
        }
        Ok(Self {
            starts_at,
            expires_at,
        })
    }

    pub fn require_current(self, at: TrustedTimeWindow) -> Result<(), StoreError> {
        if at.earliest() < self.starts_at || at.latest() >= self.expires_at {
            return Err(StoreError::Forbidden(
                "delegation is outside its validity window".into(),
            ));
        }
        Ok(())
    }

    pub fn duration(self) -> u64 {
        self.expires_at - self.starts_at
    }

    pub fn expires_at(self) -> u64 {
        self.expires_at
    }

    pub(crate) fn contained_by(self, parent: Self) -> bool {
        self.starts_at >= parent.starts_at && self.expires_at <= parent.expires_at
    }
}

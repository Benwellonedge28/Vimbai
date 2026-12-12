//! Enforce numerical delegation limits supplied by a trusted policy.

use std::num::NonZeroU64;

use vimbai_store::{read::refused, StoreError};

use super::expiration::DelegationWindow;

#[derive(Clone, Copy)]
pub struct DelegationConstraints {
    pub window: DelegationWindow,
    pub maximum_operations: NonZeroU64,
    pub remaining_hops: u64,
}

impl DelegationConstraints {
    pub(crate) fn attenuated_by(self, parent: Self) -> bool {
        self.window.contained_by(parent.window)
            && self.maximum_operations <= parent.maximum_operations
            && self.remaining_hops < parent.remaining_hops
    }

    pub fn require_budget(
        self,
        maximum_duration: u64,
        maximum_operations: u64,
    ) -> Result<(), StoreError> {
        if self.window.duration() > maximum_duration
            || self.maximum_operations.get() > maximum_operations
        {
            return Err(refused(
                "delegation exceeds the trusted duration or operation budget",
            ));
        }
        Ok(())
    }
}

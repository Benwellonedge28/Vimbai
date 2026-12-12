//! Byte budgets for trusted security documents and configuration.

use std::num::NonZeroUsize;

#[derive(Clone, Copy)]
pub struct ByteBudget(NonZeroUsize);

impl ByteBudget {
    pub fn new(limit: NonZeroUsize) -> Self {
        Self(limit)
    }

    pub fn contains(self, bytes: usize) -> bool {
        bytes <= self.0.get()
    }

    /// Read one extra byte to detect an oversized input without relying on metadata.
    pub(super) fn probe_limit(self) -> Option<u64> {
        u64::try_from(self.0.get()).ok()?.checked_add(1)
    }
}

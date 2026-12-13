//! Measure policy work using a caller-supplied nonzero budget.

use std::num::NonZeroUsize;

#[derive(Clone, Copy)]
pub(crate) struct PolicyBudget(pub(crate) NonZeroUsize);

impl PolicyBudget {
    /// Allow one extra result to distinguish a complete query from truncation.
    pub(crate) fn probe_limit(self) -> Option<usize> {
        self.0.get().checked_add(1)
    }

    pub(crate) fn allows(self, count: usize) -> bool {
        count <= self.0.get()
    }
}

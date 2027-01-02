//! A correction's effect told two ways: the figure as it was known before it, and as restated after it. Neither replaces the other.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    pub as_known: Money,
    pub restated: Money,
}

pub fn of(before: &Money, change: &Money) -> Impact {
    Impact {
        as_known: before.clone(),
        restated: before.plus(change),
    }
}

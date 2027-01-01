//! An account's opening, movements and closing, all read at one cut.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceAtCut {
    pub cut: u64,
    pub opening: Money,
    pub movements: Money,
    pub closing: Money,
}

impl BalanceAtCut {
    pub fn adds_up(&self) -> bool {
        self.opening.plus(&self.movements) == self.closing
    }
}

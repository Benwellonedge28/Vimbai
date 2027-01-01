//! The control account's figure as the ledger holds it. Nothing that is only expected is folded in.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actual {
    pub currency: String,
    pub amount: Money,
    pub cut: u64,
}

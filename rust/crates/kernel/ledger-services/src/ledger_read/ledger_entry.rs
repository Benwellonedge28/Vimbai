//! One line of a ledger: the entry and the line it came from, its day, and the side and amount it moved, never folded into a signed
//! number that hides which side it was.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerLine {
    pub entry: String,
    pub line: u32,
    pub effective: String,
    pub account: String,
    pub currency: String,
    pub debit: Money,
    pub credit: Money,
    pub description: String,
}

impl LedgerLine {
    /// The movement on the account's own side: positive when it grew.
    pub fn on_side(&self, debit_normal: bool) -> Money {
        if debit_normal {
            self.debit.minus(&self.credit)
        } else {
            self.credit.minus(&self.debit)
        }
    }
}

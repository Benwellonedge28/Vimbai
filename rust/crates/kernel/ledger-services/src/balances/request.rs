//! A balance request: the account, the basis, the days and the currency. None is left to a default.

use crate::balances::balance_basis::Measure;
use crate::ledger_read::Window;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceRequest {
    pub account: String,
    pub measure: Measure,
    pub window: Window,
    /// The Book's own currency is written as an empty string.
    pub currency: String,
}

//! One row per account and currency: its number, its currency, and its figure in the debit or the credit column by its sign. An
//! account the chart does not hold is shown by its number and said to be unknown; it is not a row of zeros.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub account: String,
    pub currency: String,
    pub in_chart: bool,
    pub debit: Money,
    pub credit: Money,
}

impl Row {
    /// A net figure, debits less credits, placed in its column.
    pub fn of(account: &str, currency: &str, in_chart: bool, net: &Money) -> Self {
        let (debit, credit) = if net.is_negative() {
            (Money::zero(), Money::zero().minus(net))
        } else {
            (net.clone(), Money::zero())
        };
        Self {
            account: account.into(),
            currency: currency.into(),
            in_chart,
            debit,
            credit,
        }
    }
}

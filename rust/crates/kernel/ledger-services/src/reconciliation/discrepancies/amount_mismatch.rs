//! Two rows that belong together with different amounts: both amounts kept, and the difference left less right.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmountMismatch {
    pub left: Money,
    pub right: Money,
    pub left_less_right: Money,
}

pub fn of(left: &Money, right: &Money) -> Option<AmountMismatch> {
    (left != right).then(|| AmountMismatch {
        left: left.clone(),
        right: right.clone(),
        left_less_right: left.minus(right),
    })
}

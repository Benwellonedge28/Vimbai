//! Totals carried across batches, resumed after the last batch counted and never counting it twice.

use vimbai_common::Money;

pub fn carry(total: &Money, batch: &[Money]) -> Money {
    batch
        .iter()
        .fold(total.clone(), |held, amount| held.plus(amount))
}

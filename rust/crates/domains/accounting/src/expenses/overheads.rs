//! Expense overheads: the pools and absorption cost accounting qualified. A USD 100 pool with USD 80 of evidenced
//! allocations keeps USD 20 unassigned; no allocation is made up for it.

pub mod allocation_bases;

pub use crate::cost_accounting::overheads::{absorption, pools};

use vimbai_common::Money;

pub fn unassigned(pool: &Money, evidenced: &[Money]) -> Money {
    pool.minus(
        &evidenced
            .iter()
            .fold(Money::zero(), |sum, amount| sum.plus(amount)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unassigned_twenty_is_kept() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            unassigned(&money("100"), &[money("50"), money("30")]),
            money("20")
        );
    }
}

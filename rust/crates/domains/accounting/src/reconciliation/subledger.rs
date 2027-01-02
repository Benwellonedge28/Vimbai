//! Sub-ledger to control account comparisons, by period and currency, reporting any population not covered.

pub mod assets;
pub mod inventory;
pub mod payables;
pub mod payroll;
pub mod receivables;
pub mod tax;

use vimbai_common::Money;

pub fn compare(detail: &[Money], control: &Money) -> Money {
    control.minus(
        &detail
            .iter()
            .fold(Money::zero(), |sum, item| sum.plus(item)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_difference_is_control_less_detail() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            compare(&[money("40"), money("60")], &money("103")),
            money("3")
        );
    }
}

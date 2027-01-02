//! Cash applied to sub-ledgers (receivables, assets, tax): each application keeps its link to the cash item and the
//! remainder not yet applied.

pub mod assets;
pub mod receivables;
pub mod tax;

use vimbai_common::Money;

pub fn unapplied(cash: &Money, applications: &[Money]) -> Money {
    cash.minus(
        &applications
            .iter()
            .fold(Money::zero(), |sum, amount| sum.plus(amount)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_applied_stays_visible() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(unapplied(&money("30"), &[money("20")]), money("10"));
    }
}

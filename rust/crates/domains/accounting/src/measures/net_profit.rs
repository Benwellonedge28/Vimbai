//! Net profit as a measure: signed income, expenses and approved adjustments at the reporting cut. A proposed adjustment is
//! shown beside the subtotal, never inside it: income of 100, verified expenses of 60 and a provisional adjustment of 3
//! give a qualified 40 and a separate proposal of 3.

use vimbai_common::Money;

pub fn subtotal(
    income: &Money,
    expenses: &Money,
    approved_adjustments: &[Money],
    proposed: &[Money],
) -> (Money, Money) {
    let add = |items: &[Money]| items.iter().fold(Money::zero(), |sum, item| sum.plus(item));
    (
        income.minus(expenses).plus(&add(approved_adjustments)),
        add(proposed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proposals_stay_outside_the_subtotal() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            subtotal(&money("100"), &money("60"), &[], &[money("-3")]),
            (money("40"), money("-3"))
        );
    }
}

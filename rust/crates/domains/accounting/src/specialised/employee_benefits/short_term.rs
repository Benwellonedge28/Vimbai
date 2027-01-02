//! Short-term benefits: recognised for the service period they were earned in, whenever payroll pays them. A correction
//! is checked as the exact difference.

use vimbai_common::Money;

pub fn accrue(earned_in_period: &Money, paid_in_period: &Money) -> (Money, Money) {
    (
        earned_in_period.clone(),
        earned_in_period.minus(paid_in_period),
    )
}

pub fn correction(recognised: &Money, corrected: &Money) -> Money {
    corrected.minus(recognised)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_expense_follows_service_not_payment() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            accrue(&money("3000"), &money("2000")),
            (money("3000"), money("1000"))
        );
        assert_eq!(correction(&money("3000"), &money("3100")), money("100"));
    }
}

//! Gross profit: revenue and its attributable cost on a comparable basis and cut. Missing cost is never replaced by zero.

use vimbai_common::Money;

pub fn gross(revenue: &Money, cost_of_sales: Option<&Money>) -> Option<Money> {
    cost_of_sales.map(|cost| revenue.minus(cost))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_cost_gives_no_gross_profit() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(gross(&money("85"), None), None);
        assert_eq!(gross(&money("85"), Some(&money("40"))), Some(money("45")));
    }
}

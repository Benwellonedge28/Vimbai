//! Gross profit as a measure: revenue with comparable cost of sales. Without cost coverage the subtotal is incomplete, not
//! equal to revenue; USD 100 with a verified USD 60 cost gives USD 40.

pub use crate::queries::gross_profit::gross;

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn no_cost_is_incomplete() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(gross(&money("100"), None), None);
        assert_eq!(gross(&money("100"), Some(&money("60"))), Some(money("40")));
    }
}

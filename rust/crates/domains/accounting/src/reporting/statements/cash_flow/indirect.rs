//! The indirect method: the recognised result, adjusted for non-cash items and working capital changes, all on a
//! compatible cut.

use vimbai_common::Money;

pub fn operating_cash(
    result: &Money,
    noncash: &[Money],
    working_capital_increase: &[Money],
) -> Money {
    let added = noncash
        .iter()
        .fold(result.clone(), |sum, item| sum.plus(item));
    working_capital_increase
        .iter()
        .fold(added, |sum, increase| sum.minus(increase))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_plus_depreciation_less_working_capital() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            operating_cash(&money("75"), &[money("12")], &[money("20")]),
            money("67")
        );
    }
}

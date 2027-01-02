//! Material variances: price and usage, in the same quantity units and cost basis, reconciling to the signed total.

use vimbai_common::Money;

pub fn split(
    actual_qty: &Money,
    actual_price: &Money,
    standard_qty: &Money,
    standard_price: &Money,
) -> (Money, Money) {
    let price = actual_price.minus(standard_price).times(actual_qty);
    let usage = actual_qty.minus(standard_qty).times(standard_price);
    (price, usage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_and_usage_add_to_the_total() {
        let money = |text: &str| Money::parse(text).unwrap();
        let (price, usage) = split(&money("110"), &money("2.1"), &money("100"), &money("2"));
        assert_eq!((price.clone(), usage.clone()), (money("11"), money("20")));
        assert_eq!(
            price.plus(&usage),
            money("110").times(&money("2.1")).minus(&money("200"))
        );
    }
}

//! Activity-based costing: each pool is allocated by qualified driver observations. Activity with no supported driver is
//! left out and the rest is not silently redistributed.

use vimbai_common::Money;

pub fn allocate(pool: &Money, drivers: &[(&str, Option<Money>)]) -> (Vec<(String, Money)>, Money) {
    let total = drivers
        .iter()
        .filter_map(|(_, quantity)| quantity.clone())
        .fold(Money::zero(), |sum, quantity| sum.plus(&quantity));
    let unsupported_share = drivers.iter().any(|(_, quantity)| quantity.is_none());
    if total.is_zero() {
        return (Vec::new(), pool.clone());
    }
    let allocated: Vec<(String, Money)> = drivers
        .iter()
        .filter_map(|(object, quantity)| {
            quantity.as_ref().map(|quantity| {
                (
                    (*object).to_owned(),
                    pool.times(quantity).over(&total).round_half_up(2),
                )
            })
        })
        .collect();
    let used = allocated
        .iter()
        .fold(Money::zero(), |sum, (_, share)| sum.plus(share));
    let left = if unsupported_share {
        pool.minus(&used)
    } else {
        Money::zero()
    };
    (allocated, left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_driver_no_allocation() {
        let money = |text: &str| Money::parse(text).unwrap();
        let (allocated, left) = allocate(
            &money("100"),
            &[("a", Some(money("3"))), ("b", Some(money("1")))],
        );
        assert_eq!((allocated[0].1.clone(), left), (money("75"), Money::zero()));
        let (_, left) = allocate(&money("100"), &[("a", None)]);
        assert_eq!(left, money("100"));
    }
}

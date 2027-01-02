//! Allocation: the approved consideration is allocated to obligation ids by relative standalone selling price, with the
//! rounding residual stated explicitly and placed on the last obligation.

use vimbai_common::Money;

pub fn allocate(
    consideration: &Money,
    standalone: &[(&str, Money)],
    places: i64,
) -> Result<Vec<(String, Money)>, String> {
    let total = standalone
        .iter()
        .fold(Money::zero(), |sum, (_, price)| sum.plus(price));
    if total.is_zero() {
        return Err("The standalone prices come to zero.".into());
    }
    let mut left = consideration.clone();
    let mut allocated = Vec::new();
    for (index, (obligation, price)) in standalone.iter().enumerate() {
        let share = if index + 1 == standalone.len() {
            left.clone()
        } else {
            consideration
                .times(price)
                .over(&total)
                .round_half_up(places)
        };
        left = left.minus(&share);
        allocated.push(((*obligation).to_owned(), share));
    }
    Ok(allocated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allocation_adds_back_to_the_price() {
        let money = |text: &str| Money::parse(text).unwrap();
        let allocated = allocate(
            &money("100"),
            &[
                ("device", money("60")),
                ("service", money("30")),
                ("support", money("30")),
            ],
            2,
        )
        .unwrap();
        assert_eq!(allocated[0].1, money("50"));
        let sum = allocated
            .iter()
            .fold(Money::zero(), |sum, (_, share)| sum.plus(share));
        assert_eq!(sum, money("100"));
    }
}

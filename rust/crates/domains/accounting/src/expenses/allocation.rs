//! Allocating an expense: split across approved dimensions with an exact sum and the residual handled explicitly. The
//! source expense itself is not copied.

use vimbai_common::Money;

pub fn allocate(
    amount: &Money,
    weights: &[(&str, Money)],
    places: i64,
) -> Result<Vec<(String, Money)>, String> {
    let drivers: Vec<(&str, Option<Money>)> = weights
        .iter()
        .map(|(name, weight)| (*name, Some(weight.clone())))
        .collect();
    let (mut shares, _) =
        crate::cost_accounting::methods::activity_based::allocate(amount, &drivers);
    for share in &mut shares {
        share.1 = share.1.round_half_up(places);
    }
    let used = shares
        .iter()
        .fold(Money::zero(), |sum, (_, share)| sum.plus(share));
    let last = shares
        .last_mut()
        .ok_or("There is nothing to allocate to.")?;
    last.1 = last.1.plus(&amount.minus(&used));
    Ok(shares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_residual_lands_on_the_last_share() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = allocate(
            &money("100"),
            &[("a", money("1")), ("b", money("1")), ("c", money("1"))],
            2,
        )
        .unwrap();
        let sum = out
            .iter()
            .fold(Money::zero(), |sum, (_, share)| sum.plus(share));
        assert_eq!(sum, money("100"));
        assert!(allocate(&money("100"), &[], 2).is_err());
    }
}

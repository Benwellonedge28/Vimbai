//! Allocating across dimensions: one qualified amount is split by validated exact shares, with the rounding basis and the
//! member that takes the residual stated.

use vimbai_common::Money;

pub fn split(
    amount: &Money,
    shares: &[(&str, Money)],
    residual_to: &str,
    places: i64,
) -> Result<Vec<(String, Money)>, String> {
    if shares
        .iter()
        .fold(Money::zero(), |sum, (_, share)| sum.plus(share))
        != Money::from_i64(1)
    {
        return Err("The shares do not add up to one.".into());
    }
    let mut out: Vec<(String, Money)> = shares
        .iter()
        .map(|(member, share)| {
            (
                (*member).to_owned(),
                amount.times(share).round_half_up(places),
            )
        })
        .collect();
    let used = out
        .iter()
        .fold(Money::zero(), |sum, (_, part)| sum.plus(part));
    let target = out
        .iter_mut()
        .find(|(member, _)| member == residual_to)
        .ok_or("The residual member is not among the shares.")?;
    target.1 = target.1.plus(&amount.minus(&used));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_named_member_takes_the_residual() {
        let money = |text: &str| Money::parse(text).unwrap();
        let third = money("1").over(&money("3"));
        let shares = [
            ("a", third.clone()),
            ("b", third.clone()),
            ("c", money("1").minus(&third).minus(&third)),
        ];
        let out = split(&money("100"), &shares, "a", 2).unwrap();
        assert_eq!(out[0].1, money("33.34"));
        assert!(split(&money("100"), &shares, "z", 2).is_err());
    }
}

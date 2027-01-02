//! Units of production: the charge is the period's accepted usage over the approved lifetime usage. A missing meter
//! reading is pending, which is different from zero use.

use vimbai_common::Money;

pub fn charge(
    basis: &Money,
    period_usage: Option<&Money>,
    lifetime_usage: &Money,
) -> Result<Money, String> {
    let usage = period_usage.ok_or("The meter reading is missing; the charge is pending.")?;
    if lifetime_usage.is_zero() {
        return Err("Lifetime usage cannot be zero.".into());
    }
    Ok(basis.times(usage).over(lifetime_usage).round_half_up(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_usage_is_pending_and_zero_usage_charges_nothing() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(charge(&money("1000"), None, &money("10000")).is_err());
        assert_eq!(
            charge(&money("1000"), Some(&Money::zero()), &money("10000")).unwrap(),
            Money::zero()
        );
        assert_eq!(
            charge(&money("1000"), Some(&money("500")), &money("10000")).unwrap(),
            money("50")
        );
    }
}

//! Allocation bases: driver quantities must be non-negative and in comparable units. With a zero denominator the amount
//! stays measurably unallocated.

use vimbai_common::Money;

pub fn validate(quantities: &[Money], units: &[&str]) -> Result<Money, String> {
    if quantities.iter().any(Money::is_negative) {
        return Err("A driver quantity is negative.".into());
    }
    if units.windows(2).any(|pair| pair[0] != pair[1]) {
        return Err("Driver units do not match.".into());
    }
    Ok(quantities
        .iter()
        .fold(Money::zero(), |sum, quantity| sum.plus(quantity)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_units_are_refused() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(validate(&[money("2"), money("3")], &["hours", "units"]).is_err());
        assert_eq!(validate(&[money("0")], &["hours"]).unwrap(), Money::zero());
    }
}

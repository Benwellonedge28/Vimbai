//! Petty cash: the accountable balance and the observed count, with the difference, for the real float. An unknown count
//! is never filled in with zero.

use vimbai_common::Money;

pub fn difference(accountable: &Money, counted: Option<&Money>) -> Result<Money, String> {
    counted
        .map(|count| count.minus(accountable))
        .ok_or_else(|| "The float has not been counted.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_uncounted_float_has_no_difference() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(difference(&money("50"), None).is_err());
        assert_eq!(
            difference(&money("50"), Some(&money("47.5"))).unwrap(),
            money("-2.5")
        );
    }
}

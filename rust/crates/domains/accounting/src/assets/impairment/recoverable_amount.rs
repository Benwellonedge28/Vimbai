//! The recoverable amount for impairment: the policy's choice between separately qualified valuations. A missing valuation
//! is not zero.

use vimbai_common::Money;

pub use crate::principles::measurement::recoverable_amount::recoverable;

pub fn from_valuations(
    fair_value_less_costs: Option<&str>,
    value_in_use: Option<&str>,
) -> Result<Money, String> {
    let parse = |text: Option<&str>| {
        text.map(Money::parse)
            .transpose()
            .map_err(|error| error.to_string())
    };
    recoverable(
        parse(fair_value_less_costs)?.as_ref(),
        parse(value_in_use)?.as_ref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_valuation_is_not_zero() {
        assert_eq!(
            from_valuations(Some("80"), Some("95")).unwrap(),
            Money::parse("95").unwrap()
        );
        assert!(from_valuations(Some("80"), None).is_err());
    }
}

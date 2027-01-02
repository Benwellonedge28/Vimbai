//! Impairment: expected losses from qualified loss inputs and the policy's criteria. Missing risk evidence is not an
//! expected loss of zero.

use vimbai_common::Money;

pub fn expected_loss(
    exposure: &Money,
    probability_of_default: Option<&Money>,
    loss_given_default: Option<&Money>,
) -> Result<Money, String> {
    match (probability_of_default, loss_given_default) {
        (Some(pd), Some(lgd)) => Ok(exposure.times(pd).times(lgd).round_half_up(6)),
        _ => Err("The risk inputs are missing; the expected loss is unknown, not zero.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_inputs_are_not_zero_loss() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            expected_loss(&money("1000"), Some(&money("0.02")), Some(&money("0.5"))).unwrap(),
            money("10")
        );
        assert!(expected_loss(&money("1000"), None, Some(&money("0.5"))).is_err());
    }
}

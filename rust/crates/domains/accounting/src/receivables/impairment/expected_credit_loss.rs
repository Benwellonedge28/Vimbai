//! Expected credit loss: consumes versioned estimates from Risk and Calculations with their treatment evidence. An unknown
//! input never defaults to a zero provision.

use vimbai_common::Money;

pub fn provision(
    exposure: &Money,
    loss_rate: Option<&Money>,
    estimate_version: Option<&str>,
) -> Result<Money, String> {
    let rate = loss_rate.ok_or("The loss rate is unknown; no provision is assumed.")?;
    estimate_version.ok_or("The estimate has no version.")?;
    Ok(exposure.times(rate).round_half_up(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_rate_is_not_a_zero_provision() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(provision(&money("100"), None, Some("v2")).is_err());
        assert_eq!(
            provision(&money("100"), Some(&money("0.15")), Some("v2")).unwrap(),
            money("15")
        );
    }
}

//! Recognising tax: from an approved tax event, the rule edition and the exact bases. A rate is never guessed and a missing
//! rate is never read as zero.

use vimbai_common::Money;

pub fn tax(
    base: &Money,
    rate: Option<&Money>,
    rule_edition: Option<&str>,
    places: i64,
) -> Result<(Money, String), String> {
    let rate = rate.ok_or("No approved rate applies; the tax is not recognised.")?;
    let edition = rule_edition.ok_or("No rule edition is named.")?;
    Ok((base.times(rate).round_half_up(places), edition.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_rate_is_not_zero() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(tax(&money("200"), None, Some("vat-2026"), 2).is_err());
        assert_eq!(
            tax(&money("200"), Some(&money("0.15")), Some("vat-2026"), 2)
                .unwrap()
                .0,
            money("30")
        );
    }
}

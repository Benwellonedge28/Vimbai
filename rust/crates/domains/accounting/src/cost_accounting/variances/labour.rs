//! Labour variances: hours (efficiency) and rate, using one standard version and accepted time. Without the hours the
//! split cannot be made.

use vimbai_common::Money;

pub fn split(
    actual_hours: Option<&Money>,
    actual_rate: &Money,
    standard_hours: &Money,
    standard_rate: &Money,
) -> Result<(Money, Money), String> {
    let hours =
        actual_hours.ok_or("The hours worked are missing, so the variance cannot be split.")?;
    Ok((
        actual_rate.minus(standard_rate).times(hours),
        hours.minus(standard_hours).times(standard_rate),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_hours_block_the_split() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(split(None, &money("12"), &money("50"), &money("10")).is_err());
        assert_eq!(
            split(Some(&money("55")), &money("12"), &money("50"), &money("10")).unwrap(),
            (money("110"), money("50"))
        );
    }
}

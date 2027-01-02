//! Measurement: the amount a policy measures from exact quantities and prices. A missing price or rate leaves the fact
//! unmeasured; it is never taken as zero.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Measured {
    Amount(Money),
    Missing(Vec<String>),
}

/// Quantity times price, converted at a rate when the price is in another currency.
pub fn measure(
    quantity: Option<&str>,
    price: Option<&str>,
    rate: Option<&str>,
    needs_rate: bool,
) -> Result<Measured, String> {
    let mut missing = Vec::new();
    if quantity.is_none() {
        missing.push("quantity".to_owned());
    }
    if price.is_none() {
        missing.push("price".to_owned());
    }
    if needs_rate && rate.is_none() {
        missing.push("rate".to_owned());
    }
    if !missing.is_empty() {
        return Ok(Measured::Missing(missing));
    }
    let parse = |text: &str| Money::parse(text).map_err(|error| error.to_string());
    let mut amount = parse(quantity.unwrap_or_default())?.times(&parse(price.unwrap_or_default())?);
    if needs_rate {
        amount = amount.times(&parse(rate.unwrap_or_default())?);
    }
    Ok(Measured::Amount(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_rate_is_not_zero() {
        assert_eq!(
            measure(Some("2"), Some("3.50"), None, true).unwrap(),
            Measured::Missing(vec!["rate".into()])
        );
        assert_eq!(
            measure(Some("2"), Some("3.50"), Some("1.1"), true).unwrap(),
            Measured::Amount(Money::parse("7.7").unwrap())
        );
        assert_eq!(
            measure(Some("2"), Some("3.50"), None, false).unwrap(),
            Measured::Amount(Money::parse("7.00").unwrap())
        );
    }
}

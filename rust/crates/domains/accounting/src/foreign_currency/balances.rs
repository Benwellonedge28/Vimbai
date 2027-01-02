//! Foreign currency balances: the original, functional and settlement balances are kept apart, and two currencies are
//! compared only with a quote.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balance {
    pub original: (Money, String),
    pub functional: (Money, String),
    pub settled: Money,
}

pub fn compare(
    a: (&Money, &str),
    b: (&Money, &str),
    quote: Option<&Money>,
) -> Result<Money, String> {
    if a.1 == b.1 {
        return Ok(a.0.minus(b.0));
    }
    let rate = quote.ok_or_else(|| format!("Comparing {} with {} needs a quote.", a.1, b.1))?;
    Ok(a.0.minus(&b.0.times(rate)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_is_needed_across_currencies() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(compare((&money("110"), "USD"), (&money("100"), "EUR"), None).is_err());
        assert_eq!(
            compare(
                (&money("110"), "USD"),
                (&money("100"), "EUR"),
                Some(&money("1.1"))
            )
            .unwrap(),
            Money::zero()
        );
    }
}

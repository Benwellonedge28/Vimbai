//! Aggregates: exact amounts of one compatible currency, over qualified cuts in scope, and only when every selected measure
//! is complete.

use vimbai_common::Money;

pub fn total(rows: &[(&str, Option<Money>)], currency: &str) -> Result<Money, String> {
    let mut sum = Money::zero();
    for (row_currency, amount) in rows {
        if *row_currency != currency {
            return Err(format!(
                "A {row_currency} amount cannot be added to {currency}."
            ));
        }
        sum = sum.plus(amount.as_ref().ok_or("A selected measure is incomplete.")?);
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currencies_and_gaps_stop_the_total() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            total(
                &[("USD", Some(money("3"))), ("USD", Some(money("4")))],
                "USD"
            )
            .unwrap(),
            money("7")
        );
        assert!(total(
            &[("USD", Some(money("3"))), ("ZAR", Some(money("4")))],
            "USD"
        )
        .is_err());
        assert!(total(&[("USD", None)], "USD").is_err());
    }
}

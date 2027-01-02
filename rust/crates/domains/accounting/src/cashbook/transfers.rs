//! Transfers between the Book's own cash accounts: both sides are linked with their currencies. This implies nothing about
//! money leaving the business, and no exchange rate is applied quietly.

use vimbai_common::Money;

pub fn link(out: (&Money, &str), into: (&Money, &str), rate: Option<&Money>) -> Result<(), String> {
    if out.1 == into.1 {
        return if out.0 == into.0 {
            Ok(())
        } else {
            Err("The two sides differ.".into())
        };
    }
    let rate = rate.ok_or("The sides are in different currencies and no rate was given.")?;
    if &out.0.times(rate) == into.0 {
        Ok(())
    } else {
        Err("The sides do not agree at the given rate.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cross_currency_transfer_needs_its_rate() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(link((&money("100"), "USD"), (&money("100"), "USD"), None).is_ok());
        assert!(link((&money("100"), "USD"), (&money("2600"), "ZWG"), None).is_err());
        assert!(link(
            (&money("100"), "USD"),
            (&money("2600"), "ZWG"),
            Some(&money("26"))
        )
        .is_ok());
    }
}

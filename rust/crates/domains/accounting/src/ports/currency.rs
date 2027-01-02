//! The currency port: Common's currency ids and authorised, dated rate observations. There is no fallback rate.

use vimbai_common::Money;

use super::Reply;

pub trait Rates {
    fn rate(&self, from: &str, to: &str, on: &str) -> Reply<Money>;
}

pub fn convert(
    rates: &impl Rates,
    amount: &Money,
    from: &str,
    to: &str,
    on: &str,
) -> Result<Money, String> {
    if from == to {
        return Ok(amount.clone());
    }
    match rates.rate(from, to, on) {
        Reply::Done(rate) => Ok(amount.times(&rate)),
        _ => Err(format!(
            "There is no authorised {from} to {to} rate for {on}."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct One;

    impl Rates for One {
        fn rate(&self, from: &str, _: &str, _: &str) -> Reply<Money> {
            if from == "USD" {
                Reply::Done(Money::parse("18.5").unwrap())
            } else {
                Reply::Pending
            }
        }
    }

    #[test]
    fn a_missing_rate_is_refused() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            convert(&One, &money("2"), "USD", "ZAR", "2027-01-05").unwrap(),
            money("37")
        );
        assert!(convert(&One, &money("2"), "EUR", "ZAR", "2027-01-05").is_err());
    }
}

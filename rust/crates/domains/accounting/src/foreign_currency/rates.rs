//! Exchange rates: a rate is chosen for a currency pair, a direction, a policy revision and a named purpose. A rate that
//! is missing stays missing; a rate for one purpose is not used for another.

pub mod effective_date;
pub mod provenance;
pub mod selection;
pub mod supersession;

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rate {
    pub from: String,
    pub to: String,
    pub purpose: String,
    pub on: String,
    pub value: Money,
    pub publisher: String,
    pub priority: u32,
    pub revision: u32,
}

pub fn for_purpose<'a>(rates: &'a [Rate], from: &str, to: &str, purpose: &str) -> Option<&'a Rate> {
    rates
        .iter()
        .find(|rate| rate.from == from && rate.to == to && rate.purpose == purpose)
}

#[cfg(test)]
pub(crate) fn rate(purpose: &str, on: &str, value: &str, priority: u32) -> Rate {
    Rate {
        from: "EUR".into(),
        to: "USD".into(),
        purpose: purpose.into(),
        on: on.into(),
        value: Money::parse(value).unwrap(),
        publisher: "central bank".into(),
        priority,
        revision: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_initial_rate_is_not_a_settlement_rate() {
        let rates = vec![rate("initial", "2027-01-05", "1.10", 1)];
        assert!(for_purpose(&rates, "EUR", "USD", "initial").is_some());
        assert!(for_purpose(&rates, "EUR", "USD", "settlement").is_none());
    }
}

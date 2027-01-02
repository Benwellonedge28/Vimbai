//! Measurement bases: historical cost, current cost, fair value, amortised cost, present value, recoverable amount and
//! estimates. A basis is resolved from the owner's valuation inputs; an unsupported basis gives no value. A measured zero
//! is a value; a missing one is not, and amounts in different currencies are never combined without a conversion cut.

pub mod amortised_cost;
pub mod current_cost;
pub mod estimation_uncertainty;
pub mod fair_value;
pub mod historical_cost;
pub mod present_value;
pub mod recoverable_amount;

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Measure {
    Measured { amount: Money, currency: String },
    Unresolved(String),
}

pub const SUPPORTED: [&str; 7] = [
    "historical_cost",
    "current_cost",
    "fair_value",
    "amortised_cost",
    "present_value",
    "recoverable_amount",
    "estimate",
];

pub fn resolve(basis: &str, input: Option<(&str, &str)>) -> Measure {
    if !SUPPORTED.contains(&basis) {
        return Measure::Unresolved(format!("{basis} is not a supported measurement basis."));
    }
    match input {
        Some((amount, currency)) => match Money::parse(amount) {
            Ok(amount) => Measure::Measured {
                amount,
                currency: currency.to_owned(),
            },
            Err(error) => Measure::Unresolved(error.to_string()),
        },
        None => Measure::Unresolved(format!("No {basis} input was provided.")),
    }
}

/// Add measures; an unresolved one or a currency mismatch without a rate stops the sum.
pub fn combine(measures: &[Measure], rates: &[(&str, Money)], into: &str) -> Result<Money, String> {
    let mut total = Money::zero();
    for measure in measures {
        match measure {
            Measure::Unresolved(reason) => return Err(reason.clone()),
            Measure::Measured { amount, currency } if currency == into => {
                total = total.plus(amount)
            }
            Measure::Measured { amount, currency } => {
                let rate = rates
                    .iter()
                    .find(|(from, _)| from == currency)
                    .map(|(_, rate)| rate)
                    .ok_or_else(|| format!("No conversion cut from {currency} to {into}."))?;
                total = total.plus(&amount.times(rate));
            }
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_measured_and_missing_is_not() {
        assert_eq!(
            resolve("fair_value", Some(("0", "USD"))),
            Measure::Measured {
                amount: Money::zero(),
                currency: "USD".into()
            }
        );
        assert!(matches!(
            resolve("fair_value", None),
            Measure::Unresolved(_)
        ));
        assert!(matches!(
            resolve("gut_feel", Some(("1", "USD"))),
            Measure::Unresolved(_)
        ));
        let mixed = [
            resolve("fair_value", Some(("10", "USD"))),
            resolve("fair_value", Some(("10", "EUR"))),
        ];
        assert!(combine(&mixed, &[], "USD").is_err());
        assert_eq!(
            combine(&mixed, &[("EUR", Money::parse("1.1").unwrap())], "USD").unwrap(),
            Money::parse("21").unwrap()
        );
    }
}

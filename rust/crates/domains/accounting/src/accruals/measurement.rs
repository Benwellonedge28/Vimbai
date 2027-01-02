//! Measuring an accrual: the exact estimated amount with the observations it rests on, its confidence and its basis. An
//! amount that cannot be measured stays unknown; it never becomes zero.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Measured {
    Estimate {
        amount: Money,
        basis: String,
        observations: Vec<String>,
    },
    Unknown,
}

pub fn measure(amount: Option<Money>, basis: &str, observations: &[&str]) -> Measured {
    match amount {
        Some(amount) if !observations.is_empty() => Measured::Estimate {
            amount,
            basis: basis.into(),
            observations: observations.iter().map(|item| (*item).to_owned()).collect(),
        },
        _ => Measured::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsupported_amount_is_unknown_not_zero() {
        assert_eq!(measure(None, "meter", &["reading-1"]), Measured::Unknown);
        assert_eq!(
            measure(Some(Money::parse("100").unwrap()), "meter", &[]),
            Measured::Unknown
        );
        assert!(matches!(
            measure(Some(Money::parse("100").unwrap()), "meter", &["reading-1"]),
            Measured::Estimate { .. }
        ));
    }
}

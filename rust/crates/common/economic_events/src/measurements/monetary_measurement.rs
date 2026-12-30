//! An amount of money that is known, missing, or written in a way that cannot be read. None of these is zero unless it says zero.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MonetaryAmount {
    Known {
        amount: Money,
        currency: String,
    },
    /// Nobody said how much.
    Missing,
    /// Something was written and it is not an amount, kept as written.
    Invalid(String),
}

impl MonetaryAmount {
    /// Reads an amount as written. Nothing written is missing; words that are not a number are invalid; "0" is a known zero.
    pub fn read(written: &str, currency: &str) -> Self {
        let written = written.trim();
        if written.is_empty() {
            return Self::Missing;
        }
        let code = currency.trim();
        if code.len() != 3 || !code.chars().all(|c| c.is_ascii_uppercase()) {
            return Self::Invalid(format!("{written} {code}"));
        }
        match Money::parse(written) {
            Ok(amount) => Self::Known {
                amount,
                currency: code.to_owned(),
            },
            Err(_) => Self::Invalid(written.to_owned()),
        }
    }

    pub fn known(&self) -> Option<(&Money, &str)> {
        match self {
            Self::Known { amount, currency } => Some((amount, currency)),
            _ => None,
        }
    }
}

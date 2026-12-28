//! An amount together with its currency.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};

use crate::errors::RepresentationError;
use crate::numeric::decimal::Decimal;
use crate::Money;

/// The name of a currency, compared letter for letter. This crate does not look it up; whether it exists, and how many decimal
/// places it has, are for the Currency crate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct CurrencyId(String);

impl CurrencyId {
    pub const LONGEST: usize = 128;

    /// Letters, digits and `.`, `_`, `:` or `-`. Nothing is changed to capitals: `usd` is not `USD`.
    pub fn new(text: &str) -> Result<Self, RepresentationError> {
        let allowed = |b: u8| b.is_ascii_alphanumeric() || b"._:-".contains(&b);
        if !text.is_empty() && text.len() <= Self::LONGEST && text.bytes().all(allowed) {
            Ok(CurrencyId(text.to_string()))
        } else {
            Err(RepresentationError::Malformed)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CurrencyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for CurrencyId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        CurrencyId::new(&text).map_err(serde::de::Error::custom)
    }
}

/// An amount in a currency. Two are equal when the currency is the same and the value is, so 5 and 5.00 dollars are equal.
///
/// There is no ordering and no `+`: both could be asked of two currencies, and must then fail. See
/// [`arithmetic`](crate::monetary::arithmetic).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurrencyAmount {
    #[serde(deserialize_with = "amount_as_text")]
    amount: Money,
    currency: CurrencyId,
}

impl CurrencyAmount {
    pub fn new(amount: Money, currency: CurrencyId) -> Self {
        CurrencyAmount { amount, currency }
    }

    pub fn amount(&self) -> &Money {
        &self.amount
    }

    pub fn currency(&self) -> &CurrencyId {
        &self.currency
    }

    /// Another amount in the same currency.
    pub(crate) fn with(&self, value: Decimal) -> Self {
        CurrencyAmount {
            amount: value.into_money(),
            currency: self.currency.clone(),
        }
    }
}

/// Only text is accepted: a JSON number may have lost its last digits on the way.
fn amount_as_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Money, D::Error> {
    let text = String::deserialize(deserializer)?;
    Money::parse(&text).map_err(serde::de::Error::custom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_dollars_are_not_five_rand_and_a_currency_is_never_assumed() {
        let of = |amount: &str, currency: &str| {
            CurrencyAmount::new(
                Money::parse(amount).expect("an amount"),
                CurrencyId::new(currency).expect("a currency"),
            )
        };
        assert_eq!(of("5", "USD"), of("5.00", "USD"));
        assert_ne!(of("5", "USD"), of("5", "ZAR"));
        assert_ne!(of("5", "USD"), of("5", "usd"));
        for wrong in ["", " ", "US D", "é"] {
            assert!(CurrencyId::new(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn it_travels_as_text_with_every_digit() {
        let text = r#"{"amount":"12345678901234567890.10","currency":"USD"}"#;
        let read: CurrencyAmount = serde_json::from_str(text).expect("read");
        assert_eq!(serde_json::to_string(&read).expect("written"), text);
        for wrong in [
            r#"{"amount":5,"currency":"USD"}"#,
            r#"{"amount":"5"}"#,
            r#"{"amount":"5","currency":""}"#,
            r#"{"amount":"5","currency":"USD","rate":"2"}"#,
        ] {
            assert!(
                serde_json::from_str::<CurrencyAmount>(wrong).is_err(),
                "{wrong}"
            );
        }
    }
}

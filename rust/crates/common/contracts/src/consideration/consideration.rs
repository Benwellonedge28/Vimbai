//! A price in a currency, with the currency's decimal places.

use vimbai_common::Money;

use crate::ContractError;

/// An amount and its currency. The amount has no part smaller than the currency has: a yen has no cents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonetaryConsideration {
    pub amount: Money,
    pub currency: String,
    pub places: i64,
}

impl MonetaryConsideration {
    pub fn new(amount: Money, currency: &str, places: i64) -> Result<Self, ContractError> {
        if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(ContractError::Unreadable {
                what: "a three-letter currency code like USD",
                said: currency.to_owned(),
            });
        }
        if !(0..=18).contains(&places) {
            return Err(ContractError::Definition(format!(
                "{currency} cannot have {places} decimal places"
            )));
        }
        if amount.is_negative() || amount.is_zero() {
            return Err(ContractError::Definition(
                "a price is more than nothing".to_owned(),
            ));
        }
        if amount.round(places) != amount {
            return Err(ContractError::Definition(format!(
                "{} has a part smaller than {currency} has; it has {places} decimal places",
                amount.to_every_place()
            )));
        }
        Ok(Self {
            amount,
            currency: currency.to_owned(),
            places,
        })
    }
}

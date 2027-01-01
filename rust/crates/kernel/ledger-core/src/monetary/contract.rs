//! An amount together with its currency. Two amounts are equal only in the same currency, and only amounts in the same currency add.

use vimbai_common::Money;

use crate::currency::reference::CurrencyRef;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonetaryAmount {
    pub amount: Money,
    pub currency: CurrencyRef,
}

impl MonetaryAmount {
    pub fn plus(&self, other: &Self) -> Result<Self, LedgerError> {
        if !self.currency.same_currency(&other.currency) {
            return Err(LedgerError::Unbalanced {
                currency: format!("{} and {}", self.currency.code(), other.currency.code()),
            });
        }
        Ok(Self {
            amount: self.amount.plus(&other.amount),
            currency: self.currency.clone(),
        })
    }

    /// Equal amount in the same currency.
    pub fn same_as(&self, other: &Self) -> bool {
        self.currency.same_currency(&other.currency) && self.amount == other.amount
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(text: &str, code: &str) -> MonetaryAmount {
        MonetaryAmount {
            amount: Money::parse(text).unwrap(),
            currency: CurrencyRef::new(code, 1).unwrap(),
        }
    }

    #[test]
    fn equal_numbers_in_different_currencies_are_not_equal_and_do_not_add() {
        assert!(!amount("10", "USD").same_as(&amount("10", "EUR")));
        assert!(amount("10", "USD").same_as(&amount("10.00", "USD")));
        assert!(amount("10", "USD").plus(&amount("5", "EUR")).is_err());
        assert!(amount("10", "USD")
            .plus(&amount("5", "USD"))
            .unwrap()
            .same_as(&amount("15", "USD")));
    }
}

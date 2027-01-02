//! An amount bound to its currency and to the basis it is stated on: as entered, in the Book's functional money, or for a report. An
//! amount is never moved from one basis to another by relabelling; a conversion makes a new amount.

use vimbai_common::Money;

use crate::currency::reference::CurrencyRef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    Transaction,
    Functional,
    Reporting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundAmount {
    pub amount: Money,
    pub currency: CurrencyRef,
    pub basis: Basis,
}

impl BoundAmount {
    /// Equal only in amount, currency and basis.
    pub fn same_as(&self, other: &Self) -> bool {
        self.amount == other.amount
            && self.currency.same_currency(&other.currency)
            && self.basis == other.basis
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_figure_on_another_basis_or_in_another_currency_is_another_amount() {
        let usd = CurrencyRef::new("USD", 1).unwrap();
        let entered = BoundAmount {
            amount: Money::parse("10").unwrap(),
            currency: usd.clone(),
            basis: Basis::Transaction,
        };
        let functional = BoundAmount {
            basis: Basis::Functional,
            ..entered.clone()
        };
        let euros = BoundAmount {
            currency: CurrencyRef::new("EUR", 1).unwrap(),
            ..entered.clone()
        };
        assert!(entered.same_as(&entered.clone()));
        assert!(!entered.same_as(&functional));
        assert!(!entered.same_as(&euros));
    }
}

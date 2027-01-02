//! Comparing two amounts: only in the same money. Across monies there is no difference to speak of, so none is given.

use std::cmp::Ordering;

use vimbai_common::Money;

use crate::monetary::contract::MonetaryAmount;

pub fn compare(first: &MonetaryAmount, second: &MonetaryAmount) -> Option<Ordering> {
    first
        .currency
        .same_currency(&second.currency)
        .then(|| first.amount.cmp(&second.amount))
}

pub fn difference(first: &MonetaryAmount, second: &MonetaryAmount) -> Option<Money> {
    first
        .currency
        .same_currency(&second.currency)
        .then(|| first.amount.minus(&second.amount))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::reference::CurrencyRef;

    #[test]
    fn amounts_in_two_monies_have_no_order_and_no_difference() {
        let at = |text: &str, code: &str| MonetaryAmount {
            amount: Money::parse(text).unwrap(),
            currency: CurrencyRef::new(code, 1).unwrap(),
        };
        assert_eq!(
            compare(&at("5", "USD"), &at("7", "USD")),
            Some(Ordering::Less)
        );
        assert_eq!(
            difference(&at("7", "USD"), &at("5", "USD")),
            Some(Money::parse("2").unwrap())
        );
        assert_eq!(compare(&at("5", "USD"), &at("7", "EUR")), None);
        assert_eq!(difference(&at("5", "USD"), &at("7", "EUR")), None);
    }
}

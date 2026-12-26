//! Which of two amounts is larger.

use std::cmp::Ordering;

use crate::errors::CommonError;
use crate::monetary::representation::CurrencyAmount;
use crate::monetary::validation::same_currency;
use crate::numeric::decimal::{compare_decimal, Decimal};
use crate::validation::WorkBudget;

/// Two currencies have no order: comparing them needs a rate and a day, and is an error here.
pub fn compare(
    a: &CurrencyAmount,
    b: &CurrencyAmount,
    budget: &mut WorkBudget,
) -> Result<Ordering, CommonError> {
    same_currency(a, b)?;
    let (left, right) = (
        Decimal::from_money(a.amount())?,
        Decimal::from_money(b.amount())?,
    );
    compare_decimal(&left, &right, budget)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ConversionError;
    use crate::monetary::representation::CurrencyId;
    use crate::validation::WorkCost;
    use crate::Money;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        })
    }

    fn of(amount: &str, currency: &str) -> CurrencyAmount {
        CurrencyAmount::new(
            Money::parse(amount).expect("an amount"),
            CurrencyId::new(currency).expect("a currency"),
        )
    }

    #[test]
    fn the_last_cent_decides_and_two_currencies_have_no_order() {
        let long = "123456789012345678901234567890";
        let (less, more) = (
            of(&format!("{long}.01"), "USD"),
            of(&format!("{long}.02"), "USD"),
        );
        assert_eq!(compare(&less, &more, &mut budget()), Ok(Ordering::Less));
        assert_eq!(
            compare(&of("5", "USD"), &of("4", "ZAR"), &mut budget()),
            Err(ConversionError::UnitMismatch.into())
        );
    }
}

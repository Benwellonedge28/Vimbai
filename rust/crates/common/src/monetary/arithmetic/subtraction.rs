//! Taking one amount from another.

use crate::errors::CommonError;
use crate::monetary::representation::CurrencyAmount;
use crate::monetary::validation::same_currency;
use crate::numeric::decimal::{subtract_decimal, Decimal};
use crate::validation::WorkBudget;

/// `a - b`, which may be below nothing.
pub fn subtract(
    a: &CurrencyAmount,
    b: &CurrencyAmount,
    budget: &mut WorkBudget,
) -> Result<CurrencyAmount, CommonError> {
    same_currency(a, b)?;
    let (left, right) = (
        Decimal::from_money(a.amount())?,
        Decimal::from_money(b.amount())?,
    );
    Ok(a.with(subtract_decimal(&left, &right, budget)?))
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
    fn more_than_there_is_can_be_taken_but_not_in_another_currency() {
        assert_eq!(
            subtract(&of("1.10", "USD"), &of("1.105", "USD"), &mut budget()),
            Ok(of("-0.005", "USD"))
        );
        assert_eq!(
            subtract(&of("5", "USD"), &of("5", "ZAR"), &mut budget()),
            Err(ConversionError::UnitMismatch.into())
        );
    }
}

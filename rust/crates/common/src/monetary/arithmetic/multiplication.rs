//! An amount times a plain number, such as a quantity.

use crate::errors::CommonError;
use crate::monetary::representation::CurrencyAmount;
use crate::numeric::decimal::{multiply_decimal, Decimal};
use crate::validation::WorkBudget;

/// Exact, with as many decimal places as it takes. An amount cannot be multiplied by an amount: dollars times dollars are not
/// dollars.
pub fn multiply(
    amount: &CurrencyAmount,
    by: &Decimal,
    budget: &mut WorkBudget,
) -> Result<CurrencyAmount, CommonError> {
    let value = Decimal::from_money(amount.amount())?;
    Ok(amount.with(multiply_decimal(&value, by, budget)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::monetary::representation::CurrencyId;
    use crate::numeric::decimal::parse_decimal;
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
    fn a_price_times_a_quantity_keeps_every_place() {
        let quantity = parse_decimal("3.333", &mut budget()).expect("a number");
        assert_eq!(
            multiply(&of("19.99", "USD"), &quantity, &mut budget()),
            Ok(of("66.62667", "USD"))
        );
        let mut nothing = WorkBudget::new(WorkCost::default());
        assert_eq!(
            multiply(&of("19.99", "USD"), &quantity, &mut nothing),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}

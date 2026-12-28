//! Adding amounts.

use crate::errors::CommonError;
use crate::monetary::representation::{CurrencyAmount, CurrencyId};
use crate::monetary::validation::same_currency;
use crate::numeric::decimal::{add_decimal, Decimal};
use crate::validation::WorkBudget;
use crate::Money;

pub fn add(
    a: &CurrencyAmount,
    b: &CurrencyAmount,
    budget: &mut WorkBudget,
) -> Result<CurrencyAmount, CommonError> {
    same_currency(a, b)?;
    let (left, right) = (
        Decimal::from_money(a.amount())?,
        Decimal::from_money(b.amount())?,
    );
    Ok(a.with(add_decimal(&left, &right, budget)?))
}

/// Add any number of amounts. The currency is named, so that the sum of none is still nothing of something.
pub fn sum<'a>(
    currency: &CurrencyId,
    amounts: impl IntoIterator<Item = &'a CurrencyAmount>,
    budget: &mut WorkBudget,
) -> Result<CurrencyAmount, CommonError> {
    let nothing = CurrencyAmount::new(Money::zero(), currency.clone());
    amounts
        .into_iter()
        .try_fold(nothing, |total, amount| add(&total, amount, budget))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ConversionError;
    use crate::validation::WorkCost;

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
    fn a_cent_added_to_a_long_amount_is_not_lost() {
        let long = of("99999999999999999999999999999.99", "USD");
        assert_eq!(
            add(&long, &of("0.01", "USD"), &mut budget()),
            Ok(of("100000000000000000000000000000", "USD"))
        );
    }

    #[test]
    fn two_currencies_are_not_added() {
        let mixed = [of("5", "USD"), of("5", "ZAR")];
        let usd = CurrencyId::new("USD").expect("a currency");
        assert_eq!(
            sum(&usd, &mixed, &mut budget()),
            Err(ConversionError::UnitMismatch.into())
        );
        assert_eq!(sum(&usd, &[], &mut budget()), Ok(of("0", "USD")));
    }
}

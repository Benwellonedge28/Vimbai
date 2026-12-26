//! An amount divided by a plain number.

use crate::errors::CommonError;
use crate::monetary::conversion::QuantizedAmount;
use crate::monetary::representation::CurrencyAmount;
use crate::numeric::decimal::{divide_decimal, Decimal};
use crate::numeric::rounding::{quantize, QuantizationPolicy};
use crate::validation::WorkBudget;

/// The exact answer, or an error when its digits never end, as when 10 is divided by 3.
pub fn divide_exactly(
    amount: &CurrencyAmount,
    by: &Decimal,
    budget: &mut WorkBudget,
) -> Result<CurrencyAmount, CommonError> {
    let value = Decimal::from_money(amount.amount())?;
    let quotient = divide_decimal(&value, by, budget)?;
    Ok(amount.with(quotient.to_decimal(budget)?))
}

/// The answer rounded once, as the policy says, with what the rounding left out.
///
/// To split an amount between people use [`allocation`](crate::monetary::allocation), whose parts add back to the amount.
pub fn divide_rounded(
    amount: &CurrencyAmount,
    by: &Decimal,
    policy: &QuantizationPolicy,
    budget: &mut WorkBudget,
) -> Result<QuantizedAmount, CommonError> {
    let value = Decimal::from_money(amount.amount())?;
    let quotient = divide_decimal(&value, by, budget)?;
    Ok(QuantizedAmount::new(
        amount,
        quantize(&quotient, policy, budget)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ArithmeticError;
    use crate::monetary::representation::CurrencyId;
    use crate::numeric::precision::Scale;
    use crate::numeric::rounding::RoundingMode;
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
    fn ten_over_four_is_exact_and_ten_over_three_needs_a_rounding() {
        let ten = of("10", "USD");
        let over = |by: i64| divide_exactly(&ten, &Decimal::from_integer(by), &mut budget());
        assert_eq!(over(4), Ok(of("2.5", "USD")));
        assert_eq!(over(3), Err(ArithmeticError::Inexact.into()));
        assert_eq!(over(0), Err(ArithmeticError::ZeroDenominator.into()));

        let policy = QuantizationPolicy::to_places(Scale::new(2), RoundingMode::HalfEven);
        let three = Decimal::from_integer(3);
        let answer = divide_rounded(&ten, &three, &policy, &mut budget()).expect("rounded");
        assert_eq!(answer.amount(), &of("3.33", "USD"));
        let left = answer.residual();
        assert_eq!(
            (left.numerator(), left.denominator()),
            (&1.into(), &300.into())
        );
    }
}

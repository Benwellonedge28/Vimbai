//! Rounding an amount and keeping what was left out.

use crate::errors::CommonError;
use crate::monetary::representation::CurrencyAmount;
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::numeric::rounding::{quantize, QuantizationPolicy, Quantized};
use crate::validation::WorkBudget;

/// A rounded amount and exactly what the rounding left out: `amount + residual` is the original.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantizedAmount {
    amount: CurrencyAmount,
    residual: Rational,
}

impl QuantizedAmount {
    /// `rounded`, in the currency of `original`.
    pub(crate) fn new(original: &CurrencyAmount, rounded: Quantized) -> Self {
        QuantizedAmount {
            residual: rounded.residual().clone(),
            amount: original.with(rounded.into_value()),
        }
    }

    pub fn amount(&self) -> &CurrencyAmount {
        &self.amount
    }

    /// In the same currency. A fraction, because a third of a cent has no end as a decimal.
    pub fn residual(&self) -> &Rational {
        &self.residual
    }
}

pub fn quantize_amount(
    amount: &CurrencyAmount,
    policy: &QuantizationPolicy,
    budget: &mut WorkBudget,
) -> Result<QuantizedAmount, CommonError> {
    let value = Rational::from_decimal(&Decimal::from_money(amount.amount())?, budget)?;
    Ok(QuantizedAmount::new(
        amount,
        quantize(&value, policy, budget)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monetary::representation::CurrencyId;
    use crate::numeric::precision::Scale;
    use crate::numeric::rounding::RoundingMode;
    use crate::validation::WorkCost;
    use crate::Money;

    #[test]
    fn what_rounding_took_is_kept_with_its_sign() {
        let mut budget = WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        });
        let policy = QuantizationPolicy::to_places(Scale::new(2), RoundingMode::HalfEven);
        for (text, rounded, left) in [("2.345", "2.34", (1, 200)), ("-2.347", "-2.35", (3, 1000))] {
            let amount = CurrencyAmount::new(
                Money::parse(text).expect("an amount"),
                CurrencyId::new("USD").expect("a currency"),
            );
            let answer = quantize_amount(&amount, &policy, &mut budget).expect("rounded");
            assert_eq!(answer.amount().amount().to_string(), rounded);
            assert_eq!(answer.amount().currency(), amount.currency());
            assert_eq!(
                (
                    answer.residual().numerator(),
                    answer.residual().denominator()
                ),
                (&left.0.into(), &left.1.into())
            );
        }
    }
}

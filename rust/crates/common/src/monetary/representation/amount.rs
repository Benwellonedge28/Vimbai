//! Reading and writing an amount within a budget.

use crate::errors::CommonError;
use crate::numeric::decimal::{parse_decimal, Decimal};
use crate::validation::{WorkBudget, WorkCost};
use crate::Money;

/// Read an amount from plain digits. `Money::parse` is more lenient; this is for amounts that must have been written properly.
pub fn read_amount(text: &str, budget: &mut WorkBudget) -> Result<Money, CommonError> {
    Ok(parse_decimal(text, budget)?.into_money())
}

/// Write an amount with every digit it has, keeping the decimal places it was given. An amount whose zeros the budget cannot pay
/// for is refused, never shortened.
pub fn write_amount(amount: &Money, budget: &mut WorkBudget) -> Result<String, CommonError> {
    let value = Decimal::from_money(amount)?;
    // a digit is more than three bits, and the zeros before or after the digits are at most the scale
    let digits = value.coefficient().bits() / 3;
    let zeros = u64::from(value.scale().get().unsigned_abs());
    let length = digits + zeros + 4;
    budget.charge(WorkCost {
        work: length,
        bytes: length,
    })?;
    Ok(amount.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;

    fn budget(size: u64) -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: size,
            bytes: size,
        })
    }

    #[test]
    fn an_amount_comes_back_as_it_was_written_however_long() {
        let long = format!("-{}.10", "1234567890".repeat(40));
        for text in ["0.05", "1200.00", "-7", long.as_str()] {
            let amount = read_amount(text, &mut budget(1_000_000)).expect("an amount");
            assert_eq!(
                write_amount(&amount, &mut budget(1_000_000)),
                Ok(text.to_string())
            );
        }
    }

    #[test]
    fn an_exponent_or_a_currency_sign_is_not_an_amount() {
        for text in ["1e3", "$5", "1,000", "", "NaN"] {
            assert!(read_amount(text, &mut budget(1_000)).is_err(), "{text}");
        }
    }

    #[test]
    fn an_amount_too_long_for_the_budget_is_refused_and_not_shortened() {
        let huge = Money::parse("1e100000").expect("an amount");
        assert_eq!(
            write_amount(&huge, &mut budget(1_000)),
            Err(ResourceError::WorkExceeded.into())
        );
        let written = write_amount(&huge, &mut budget(1_000_000)).expect("within budget");
        assert_eq!(written.len(), 100_001);
    }
}

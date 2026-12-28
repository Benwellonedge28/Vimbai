//! Whole-number arithmetic that asks the budget first.

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::Zero;

use crate::errors::{ArithmeticError, CommonError, ResourceError};
use crate::validation::{WorkBudget, WorkCost};

/// The 64-bit words needed to hold a number.
pub(crate) fn words(value: &BigInt) -> u64 {
    words_for_bits(value.bits())
}

fn words_for_bits(bits: u64) -> u64 {
    bits / 64 + 1
}

/// Charge for multiplying numbers of these sizes, or for dividing one by the other.
pub(crate) fn charge_product(budget: &mut WorkBudget, a: u64, b: u64) -> Result<(), ResourceError> {
    let work = a.checked_mul(b).ok_or(ResourceError::CostOverflow)?;
    let held = a.checked_add(b).ok_or(ResourceError::CostOverflow)?;
    charge_words(budget, work, held)
}

fn charge_words(budget: &mut WorkBudget, work: u64, held: u64) -> Result<(), ResourceError> {
    let bytes = held.checked_mul(8).ok_or(ResourceError::CostOverflow)?;
    budget.charge_passing(WorkCost { work, bytes })
}

fn charge_sum(budget: &mut WorkBudget, a: &BigInt, b: &BigInt) -> Result<(), ResourceError> {
    let longest = words(a).max(words(b)) + 1;
    charge_words(budget, longest, longest)
}

pub fn checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, CommonError> {
    charge_sum(budget, a, b)?;
    Ok(a + b)
}

pub fn checked_subtract(
    a: &BigInt,
    b: &BigInt,
    budget: &mut WorkBudget,
) -> Result<BigInt, CommonError> {
    charge_sum(budget, a, b)?;
    Ok(a - b)
}

pub fn checked_multiply(
    a: &BigInt,
    b: &BigInt,
    budget: &mut WorkBudget,
) -> Result<BigInt, CommonError> {
    charge_product(budget, words(a), words(b))?;
    Ok(a * b)
}

/// Divide and keep what is left over: `(quotient, remainder)`. The quotient is cut toward zero and the remainder has the
/// sign of `a`, so `quotient * b + remainder` is `a` again.
pub fn checked_divide(
    a: &BigInt,
    b: &BigInt,
    budget: &mut WorkBudget,
) -> Result<(BigInt, BigInt), CommonError> {
    if b.is_zero() {
        return Err(ArithmeticError::ZeroDenominator.into());
    }
    charge_product(budget, words(a), words(b))?;
    let quotient = a / b;
    let remainder = a - &quotient * b;
    Ok((quotient, remainder))
}

/// Ten to a whole power. The size of the answer is charged before any of it is built.
pub fn power_of_ten(exponent: u64, budget: &mut WorkBudget) -> Result<BigInt, CommonError> {
    // a digit needs a little under 10/3 bits
    let bits = exponent
        .checked_mul(10)
        .ok_or(ResourceError::CostOverflow)?
        / 3;
    let size = words_for_bits(bits);
    charge_product(budget, size, size)?;
    let exponent = u32::try_from(exponent).map_err(|_| ResourceError::CostOverflow)?;
    Ok(BigInt::from(10).pow(exponent))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    #[test]
    fn one_more_than_the_largest_machine_number_does_not_wrap_round() {
        let largest = BigInt::from(u64::MAX);
        let next = checked_add(&largest, &BigInt::from(1), &mut plenty()).expect("fits");
        assert_eq!(next.to_string(), "18446744073709551616");
        let back = checked_subtract(&next, &largest, &mut plenty()).expect("fits");
        assert_eq!(back, BigInt::from(1));
    }

    #[test]
    fn a_division_gives_back_what_it_was_given() {
        for (a, b, quotient, remainder) in [(7, 2, 3, 1), (-7, 2, -3, -1), (7, -2, -3, 1)] {
            let (a, b) = (BigInt::from(a), BigInt::from(b));
            let (q, r) = checked_divide(&a, &b, &mut plenty()).expect("divides");
            assert_eq!(
                (&q, &r),
                (&BigInt::from(quotient), &BigInt::from(remainder))
            );
            assert_eq!(q * b + r, a);
        }
        assert_eq!(
            checked_divide(&BigInt::from(0), &BigInt::from(0), &mut plenty()),
            Err(ArithmeticError::ZeroDenominator.into())
        );
    }

    #[test]
    fn a_long_number_past_the_budget_is_refused_and_not_shortened() {
        let long: BigInt = "9".repeat(60).parse().expect("digits");
        let mut small = WorkBudget::new(WorkCost {
            work: 3,
            bytes: 1_000,
        });
        assert_eq!(
            checked_add(&long, &long, &mut small),
            Err(ResourceError::WorkExceeded.into())
        );
        assert_eq!(small.work_left(), 3);
    }

    #[test]
    fn an_enormous_power_is_refused_before_it_is_built() {
        assert_eq!(
            power_of_ten(3, &mut plenty()).expect("small"),
            BigInt::from(1_000)
        );
        for exponent in [1_000_000_000, u64::MAX / 10, u64::MAX] {
            let mut budget = plenty();
            assert!(power_of_ten(exponent, &mut budget).is_err());
            assert_eq!(budget.bytes_peak(), 0);
        }
    }

    #[test]
    fn the_cost_of_a_power_covers_what_is_built() {
        for exponent in [0, 1, 19, 20, 1_000, 5_000] {
            let mut budget = plenty();
            let power = power_of_ten(exponent, &mut budget).expect("within budget");
            assert!(budget.bytes_peak() >= words(&power) * 8, "{exponent}");
        }
    }
}

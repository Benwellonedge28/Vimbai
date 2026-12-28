//! Which of two decimals is larger.

use std::cmp::Ordering;

use bigdecimal::num_bigint::{BigInt, Sign};
use bigdecimal::num_traits::Signed;

use super::Decimal;
use crate::errors::CommonError;
use crate::numeric::integer::{charge_product, words};
use crate::validation::WorkBudget;

/// Compare the values, whatever places they were written with.
pub fn compare_decimal(
    a: &Decimal,
    b: &Decimal,
    budget: &mut WorkBudget,
) -> Result<Ordering, CommonError> {
    let (a_words, b_words) = (words(&a.coefficient()), words(&b.coefficient()));
    // lining the two up never makes either much longer than the longer one already is; see `by_value`
    let longest = a_words.max(b_words).saturating_add(1);
    charge_product(budget, longest, longest)?;
    Ok(by_value(a, b))
}

/// The comparison itself. It never writes out the zeros of a far-away scale: when one value is plainly longer than the other
/// their lengths decide, and otherwise the scales are no further apart than the digits already held.
fn by_value(a: &Decimal, b: &Decimal) -> Ordering {
    let by_sign = a.sign().cmp(&b.sign());
    if by_sign.is_ne() || a.is_zero() {
        return by_sign;
    }
    let (a_digits, b_digits) = (a.coefficient(), b.coefficient());
    let (a_low, a_high) = magnitude(&a_digits, a);
    let (b_low, b_high) = magnitude(&b_digits, b);
    let by_size = if a_low > b_high {
        Ordering::Greater
    } else if b_low > a_high {
        Ordering::Less
    } else {
        let apart = u32::try_from(a.scale().distance(b.scale())).unwrap_or(u32::MAX);
        let raise = |digits: &BigInt| digits.abs() * BigInt::from(10).pow(apart);
        if a.scale() < b.scale() {
            raise(&a_digits).cmp(&b_digits.abs())
        } else {
            a_digits.abs().cmp(&raise(&b_digits))
        }
    };
    if a.sign() == Sign::Minus {
        by_size.reverse()
    } else {
        by_size
    }
}

/// Two powers of ten the value lies between, from its length in bits.
fn magnitude(digits: &BigInt, value: &Decimal) -> (i128, i128) {
    let bits = i128::from(digits.bits());
    let scale = i128::from(value.scale().get());
    (
        (bits - 1) * 30_102 / 100_000 - scale,
        bits * 30_103 / 100_000 + 1 - scale,
    )
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        by_value(self, other).is_eq()
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        by_value(self, other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::precision::Scale;
    use crate::validation::WorkCost;

    fn d(coefficient: i64, places: i32) -> Decimal {
        Decimal::from_parts(coefficient.into(), Scale::new(places))
    }

    #[test]
    fn values_are_ordered_by_what_they_are_worth() {
        // smallest first
        let ordered = [
            d(-1, -2_000_000_000),
            d(-25, 1),
            d(-2, 0),
            d(-1, 2_000_000_000),
            d(0, 5),
            d(1, 2_000_000_000),
            d(9, 2),
            d(1, 1),
            d(1_001, 4),
            d(2, 0),
            d(1, -2_000_000_000),
        ];
        for (i, a) in ordered.iter().enumerate() {
            for (j, b) in ordered.iter().enumerate() {
                assert_eq!(a.cmp(b), i.cmp(&j), "{i} {j}");
            }
        }
        assert_eq!(d(0, 9), d(0, -9));
        assert_eq!(d(-150, 2), d(-15, 1));
    }

    #[test]
    fn it_agrees_with_whole_number_comparison_over_many_scales() {
        let numbers = [
            -1_000, -999, -101, -100, -10, -1, 0, 1, 9, 10, 99, 100, 1_001,
        ];
        for a in numbers {
            for b in numbers {
                for (p, q) in [(0, 0), (0, 3), (3, 0), (2, 5), (7, 1)] {
                    let raised = |n: i64, places: i32| n * 10_i64.pow((7 - places).unsigned_abs());
                    assert_eq!(
                        d(a, p).cmp(&d(b, q)),
                        raised(a, p).cmp(&raised(b, q)),
                        "{a}e-{p} {b}e-{q}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_last_digit_of_a_long_number_counts() {
        let long = |last: &str| {
            let digits: BigInt = format!("{}{last}", "7".repeat(90)).parse().expect("digits");
            Decimal::from_parts(digits, Scale::new(30))
        };
        assert!(long("1") < long("2"));
    }

    #[test]
    fn a_comparison_the_budget_cannot_pay_for_is_refused() {
        let mut nothing = WorkBudget::new(WorkCost::default());
        assert_eq!(
            compare_decimal(&d(1, 0), &d(2, 0), &mut nothing),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}

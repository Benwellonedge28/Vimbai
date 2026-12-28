//! Admitting a plain number from outside. For an amount of money use `monetary::validation`.

use super::{admit_in_range, WorkBudget};
use crate::errors::{CommonError, ConversionError};
use crate::numeric::decimal::{parse_decimal, Decimal};
use crate::numeric::fractions::Rational;
use crate::numeric::precision::{is_representable, Scale};
use crate::primitives::ranges::Interval;

/// What the caller accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberRule {
    pub allowed: Interval<Decimal>,
    /// The most decimal places the value may need. `None` accepts any number, and [`Scale::WHOLE`] only whole numbers.
    pub places: Option<Scale>,
}

/// Read a number from plain digits. Badly written, outside the range, too many places and too long for the budget are four
/// different errors.
pub fn admit_number(
    text: &str,
    rule: &NumberRule,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    let value = admit_in_range(parse_decimal(text, budget)?, &rule.allowed)?;
    if let Some(places) = rule.places {
        let exact = Rational::from_decimal(&value, budget)?;
        if !is_representable(&exact, places, budget)? {
            return Err(ConversionError::Inexact.into());
        }
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::{ResourceError, ValidationError};
    use crate::validation::WorkCost;

    #[test]
    fn each_way_of_being_wrong_has_its_own_error() {
        let rule = NumberRule {
            allowed: Interval::half_open(Decimal::from_integer(0), Decimal::from_integer(100))
                .expect("a range"),
            places: Some(Scale::new(1)),
        };
        let admit = |text: &str, size| {
            let mut budget = WorkBudget::new(WorkCost {
                work: size,
                bytes: size,
            });
            admit_number(text, &rule, &mut budget).map(|value| value.into_money().to_string())
        };
        assert_eq!(admit("99.90", 10_000), Ok("99.90".into()));
        assert_eq!(
            admit("100", 10_000),
            Err(ValidationError::OutOfRange.into())
        );
        assert_eq!(admit("1.25", 10_000), Err(ConversionError::Inexact.into()));
        assert_eq!(admit("5", 0), Err(ResourceError::WorkExceeded.into()));
        assert!(matches!(
            admit("five", 10_000),
            Err(CommonError::Representation(_))
        ));
    }
}

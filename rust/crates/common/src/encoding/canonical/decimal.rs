//! Decimals in their one written form. The form itself is defined in `numeric::decimal`.

use crate::errors::{CommonError, ConversionError, RepresentationError};
use crate::foundation::{Name, SemanticEdition};
use crate::numeric::decimal::{
    canonical_decimal, parse_decimal, Decimal, CANONICAL_EDITION, CANONICAL_NAME,
};
use crate::numeric::integer::{checked_divide, checked_multiply, power_of_ten};
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;

fn write(value: &Decimal, budget: &mut WorkBudget) -> Result<String, CommonError> {
    let edition = SemanticEdition::new(Name::new(CANONICAL_NAME)?, CANONICAL_EDITION)?;
    canonical_decimal(value, &edition, budget)
}

/// Read a decimal that must already be in its one form. `1.50` is refused, although `1.5` is the same number.
pub fn read_canonical_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, CommonError> {
    let value = parse_decimal(text, budget)?;
    if write(&value, budget)? == text {
        Ok(value)
    } else {
        Err(RepresentationError::NonCanonical.into())
    }
}

/// A decimal in its one form, and apart from it the number of places it was stated with, for evidence that has to show `1.50`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatedDecimal {
    pub text: String,
    pub places: Scale,
}

pub fn write_stated(
    value: &Decimal,
    budget: &mut WorkBudget,
) -> Result<StatedDecimal, CommonError> {
    Ok(StatedDecimal {
        text: write(value, budget)?,
        places: value.scale(),
    })
}

/// The decimal with the places it was stated with. Too few places for its digits is an error.
pub fn read_stated(
    stated: &StatedDecimal,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    let value = read_canonical_decimal(&stated.text, budget)?;
    let (from, to) = (value.scale(), stated.places);
    if value.is_zero() {
        return Ok(Decimal::from_parts(0.into(), to));
    }
    let power = power_of_ten(from.distance(to), budget)?;
    if from <= to {
        let raised = checked_multiply(&value.coefficient(), &power, budget)?;
        return Ok(Decimal::from_parts(raised, to));
    }
    let (quotient, remainder) = checked_divide(&value.coefficient(), &power, budget)?;
    if remainder == 0.into() {
        Ok(Decimal::from_parts(quotient, to))
    } else {
        Err(ConversionError::Inexact.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::WorkCost;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 10_000,
            bytes: 10_000,
        })
    }

    #[test]
    fn only_the_one_form_is_read() {
        let digits = "9007199254740993.0100001";
        let value = read_canonical_decimal(digits, &mut budget()).expect("a number");
        assert_eq!(value.into_money().to_string(), digits);
        for other in ["1.50", "01", "-0", "0.0", "+1"] {
            assert!(
                read_canonical_decimal(other, &mut budget()).is_err(),
                "{other}"
            );
        }
    }

    #[test]
    fn the_places_a_number_was_stated_with_are_kept_beside_it() {
        for (coefficient, places, text) in [
            (150, 2, "1.5"),
            (0, 2, "0"),
            (15, -2, "1500"),
            (-7, 0, "-7"),
        ] {
            let value = Decimal::from_parts(coefficient.into(), Scale::new(places));
            let stated = write_stated(&value, &mut budget()).expect("written");
            assert_eq!((stated.text.as_str(), stated.places), (text, value.scale()));
            let back = read_stated(&stated, &mut budget()).expect("read");
            assert_eq!(back.scale(), value.scale());
            assert_eq!(back.coefficient(), value.coefficient());
        }
        let too_few = StatedDecimal {
            text: "1.25".into(),
            places: Scale::new(1),
        };
        assert_eq!(
            read_stated(&too_few, &mut budget()),
            Err(ConversionError::Inexact.into())
        );
    }
}

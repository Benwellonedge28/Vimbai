//! Reading a decimal from text.

use bigdecimal::num_bigint::BigInt;

use super::Decimal;
use crate::errors::{CommonError, RepresentationError, ResourceError};
use crate::numeric::integer::charge_product;
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;

/// Read `-12.50`: an optional minus, digits, and optionally a point with digits after it.
///
/// Nothing else is accepted: no spaces, plus sign, exponent, thousands separators, `NaN` or `Infinity`. An exponent lets ten
/// characters ask for a number of any length, and a comma means different things in different countries. Older text in other
/// forms is for `compatibility`. The length is charged before the number is built.
pub fn parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, CommonError> {
    let length = u64::try_from(text.len()).map_err(|_| ResourceError::CostOverflow)?;
    charge_product(budget, length / 8 + 1, 1)?;
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((_, "")) => return Err(RepresentationError::Malformed.into()),
        Some(parts) => parts,
        None => (unsigned, ""),
    };
    let digits_only = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !digits_only(whole) || !digits_only(fraction) {
        return Err(RepresentationError::Malformed.into());
    }
    // building the number multiplies as it goes, so its cost is that of a square; 19 digits fill a word
    let size = length / 19 + 1;
    charge_product(budget, size, size)?;
    let places = i64::try_from(fraction.len()).map_err(|_| ResourceError::CostOverflow)?;
    let scale = Scale::try_from_i64(places)?;
    let mut digits = String::with_capacity(text.len());
    digits.extend([&text[..text.len() - unsigned.len()], whole, fraction]);
    let coefficient: BigInt = digits.parse().map_err(|_| RepresentationError::Malformed)?;
    Ok(Decimal::from_parts(coefficient, scale))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    #[test]
    fn digits_a_minus_and_a_point_are_read_exactly() {
        for (text, coefficient, places) in [
            ("0", 0, 0),
            ("-12.50", -1_250, 2),
            ("001.2300", 12_300, 4),
            ("0.0000001", 1, 7),
            ("-0.00", 0, 2),
        ] {
            let value = parse_decimal(text, &mut plenty()).expect(text);
            assert_eq!(*value.coefficient(), BigInt::from(coefficient), "{text}");
            assert_eq!(value.scale(), Scale::new(places), "{text}");
        }
    }

    #[test]
    fn anything_else_is_refused() {
        for text in [
            "", "-", ".", "5.", ".5", "+5", "--5", "1e5", "1E-2", "1,000", "1_000", " 1", "1 ",
            "1.2.3", "1.-2", "NaN", "Infinity", "-inf", "0x10", "٣", "½", "null",
        ] {
            assert_eq!(
                parse_decimal(text, &mut plenty()),
                Err(RepresentationError::Malformed.into()),
                "{text}"
            );
        }
    }

    #[test]
    fn a_long_number_is_paid_for_before_it_is_built() {
        let long = "9".repeat(10_000);
        assert!(parse_decimal(&long, &mut plenty()).is_ok());
        let mut small = WorkBudget::new(WorkCost {
            work: 2_000,
            bytes: 1_000_000,
        });
        assert_eq!(
            parse_decimal(&long, &mut small),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}

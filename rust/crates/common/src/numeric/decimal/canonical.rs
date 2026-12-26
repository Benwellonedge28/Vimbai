//! The one written form of a decimal.

use super::Decimal;
use crate::errors::{CommonError, CompatibilityError, ResourceError};
use crate::foundation::SemanticEdition;
use crate::numeric::integer::{charge_product, words};
use crate::validation::WorkBudget;

/// The name and edition of the form written here.
pub const CANONICAL_NAME: &str = "common.decimal_text";
pub const CANONICAL_EDITION: u32 = 1;

/// Write a decimal so that equal values give the same text: `1.23`, `-0.5`, `0`. There is no exponent, no plus sign and no zero
/// that could be left out, and minus zero is `0`.
///
/// The places the number was first written with are not in this text. Bytes that were hashed earlier in another form keep that
/// form; this one does not replace them.
pub fn canonical_decimal(
    value: &Decimal,
    edition: &SemanticEdition,
    budget: &mut WorkBudget,
) -> Result<String, CommonError> {
    if edition.name().as_str() != CANONICAL_NAME {
        return Err(CompatibilityError::UnknownFormat.into());
    }
    if edition.edition() != CANONICAL_EDITION {
        return Err(CompatibilityError::UnknownEdition.into());
    }
    if value.is_zero() {
        return Ok("0".to_string());
    }
    let coefficient = value.coefficient();
    // writing a number out divides as it goes, so its cost is that of a square; then the zeros its scale adds
    let size = words(&coefficient);
    charge_product(budget, size, size)?;
    let places = value.scale().get();
    let added = u64::from(places.unsigned_abs());
    charge_product(budget, added / 8 + 1, 1)?;

    let digits = coefficient.magnitude().to_string();
    let added = usize::try_from(added).map_err(|_| ResourceError::CostOverflow)?;
    let mut text = String::with_capacity(digits.len() + added + 3);
    if coefficient.sign() == bigdecimal::num_bigint::Sign::Minus {
        text.push('-');
    }
    if places <= 0 {
        text.push_str(&digits);
        text.extend(std::iter::repeat_n('0', added));
        return Ok(text);
    }
    if digits.len() > added {
        let (whole, fraction) = digits.split_at(digits.len() - added);
        text.push_str(whole);
        text.push('.');
        text.push_str(fraction);
    } else {
        text.push_str("0.");
        text.extend(std::iter::repeat_n('0', added - digits.len()));
        text.push_str(&digits);
    }
    let kept = text.trim_end_matches('0').trim_end_matches('.').len();
    text.truncate(kept);
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::Name;
    use crate::numeric::decimal::parse_decimal;
    use crate::numeric::precision::Scale;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    fn edition(name: &str, number: u32) -> SemanticEdition {
        SemanticEdition::new(Name::new(name).expect("a name"), number).expect("an edition")
    }

    fn written(value: &Decimal) -> Result<String, CommonError> {
        canonical_decimal(
            value,
            &edition(CANONICAL_NAME, CANONICAL_EDITION),
            &mut plenty(),
        )
    }

    #[test]
    fn equal_values_are_written_alike() {
        for (text, expected) in [
            ("001.2300", "1.23"),
            ("-0.00", "0"),
            ("0.0000001", "0.0000001"),
            ("-0.50", "-0.5"),
            ("100", "100"),
            ("100.00", "100"),
            ("10.01", "10.01"),
        ] {
            let value = parse_decimal(text, &mut plenty()).expect("a decimal");
            let canonical = written(&value).expect("fits");
            assert_eq!(canonical, expected);
            let read = parse_decimal(&canonical, &mut plenty()).expect("reads back");
            assert_eq!(read, value);
            assert_eq!(written(&read).as_deref(), Ok(expected));
        }
        let thousands = Decimal::from_parts((-12).into(), Scale::new(-3));
        assert_eq!(written(&thousands).as_deref(), Ok("-12000"));
    }

    #[test]
    fn another_edition_or_format_is_refused() {
        let one = Decimal::from_integer(1);
        for (name, number, error) in [
            (CANONICAL_NAME, 2, CompatibilityError::UnknownEdition),
            ("common.other", 1, CompatibilityError::UnknownFormat),
        ] {
            assert_eq!(
                canonical_decimal(&one, &edition(name, number), &mut plenty()),
                Err(error.into())
            );
        }
    }

    #[test]
    fn zeros_past_the_budget_are_not_written() {
        for places in [2_000_000_000, -2_000_000_000] {
            let far = Decimal::from_parts(1.into(), Scale::new(places));
            assert_eq!(written(&far), Err(ResourceError::WorkExceeded.into()));
        }
    }
}

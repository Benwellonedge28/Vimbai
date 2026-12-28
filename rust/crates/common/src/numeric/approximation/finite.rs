//! Reading numbers that another program worked out in floating point. Here a decimal is always finite; text may not be.

use crate::errors::{ArithmeticError, CommonError, RepresentationError};
use crate::numeric::decimal::{parse_decimal, Decimal};
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;

/// Digits, with an exponent if there is one: `0.1`, `1e-7`, `6.02E+23`. The value is exactly what is printed.
///
/// "Not a number" and infinity mean that a calculation went wrong, so they are an error of their own and never zero.
pub fn read_finite(text: &str, budget: &mut WorkBudget) -> Result<Decimal, CommonError> {
    let word = text.trim_start_matches(['+', '-']).to_ascii_lowercase();
    if ["nan", "inf", "infinity"].contains(&word.as_str()) {
        return Err(ArithmeticError::Undefined.into());
    }
    let Some((digits, exponent)) = text.split_once(['e', 'E']) else {
        return parse_decimal(text, budget);
    };
    let bare = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    if bare.is_empty() || !bare.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(RepresentationError::Malformed.into());
    }
    let digits = parse_decimal(digits, budget)?;
    let exponent: i32 = exponent.parse().map_err(|_| ArithmeticError::Overflow)?;
    // only the place of the point moves, so a huge exponent costs nothing here
    let scale = digits.scale().minus(Scale::new(exponent))?;
    Ok(Decimal::from_parts(
        digits.coefficient().into_owned(),
        scale,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::error_bounds::tests::{budget, d};
    use super::*;

    #[test]
    fn a_printed_number_is_read_exactly_as_printed() {
        for (text, plain) in [
            ("0.1", "0.1"),
            ("1e-7", "0.0000001"),
            ("-6.02E+3", "-6020"),
            ("9007199254740993", "9007199254740993"),
        ] {
            assert_eq!(read_finite(text, &mut budget()), Ok(d(plain)), "{text}");
        }
    }

    #[test]
    fn a_failed_calculation_is_not_zero_and_not_mere_bad_writing() {
        for text in ["NaN", "-inf", "Infinity"] {
            let undefined = Err(ArithmeticError::Undefined.into());
            assert_eq!(read_finite(text, &mut budget()), undefined, "{text}");
        }
        for text in ["", "e5", "1e", "1e+-5", "1e5.0", "1e5e5", "12,5"] {
            let refused = read_finite(text, &mut budget());
            assert!(
                matches!(refused, Err(CommonError::Representation(_))),
                "{text}"
            );
        }
        let far = read_finite("1e99999999999", &mut budget());
        assert_eq!(far, Err(ArithmeticError::Overflow.into()));
    }
}

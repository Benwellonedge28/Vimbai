//! What a value in an old JSON record meant.

use serde_json::Value;

use super::{parse_legacy_decimal_text, LegacyDecimal, LegacyFormat};
use crate::errors::{CommonError, ValidationError};
use crate::primitives::values::Presence;
use crate::validation::WorkBudget;

/// Older programs wrote null for an amount that was nothing. Whoever reads their records has to say whether these are such records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NullMeans {
    Zero,
    Missing,
}

/// The amount in an old record. A field that is not there at all is always an error.
///
/// A JSON number with a point counts as printed from a float: it is exact as printed, but may not be what was typed.
pub fn legacy_amount(
    value: Presence<&Value>,
    null: NullMeans,
    budget: &mut WorkBudget,
) -> Result<LegacyDecimal, CommonError> {
    let mut parse =
        |text: &str, format| parse_legacy_decimal_text(Presence::Present(text), format, budget);
    match value {
        Presence::Absent => Err(ValidationError::Missing.into()),
        Presence::Null | Presence::Present(Value::Null) => match null {
            NullMeans::Zero => parse("0", LegacyFormat::PlainText),
            NullMeans::Missing => Err(ValidationError::Null.into()),
        },
        Presence::Present(Value::String(text)) => parse(text, LegacyFormat::PlainText),
        Presence::Present(Value::Number(number)) if number.is_i64() || number.is_u64() => {
            parse(&number.to_string(), LegacyFormat::PlainText)
        }
        Presence::Present(Value::Number(number)) => {
            parse(&number.to_string(), LegacyFormat::PrintedFloat)
        }
        Presence::Present(_) => Err(ValidationError::Malformed.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::legacy_decimal_text::tests::budget;
    use super::*;
    use serde_json::json;

    fn read(value: Presence<&Value>, null: NullMeans) -> Result<String, CommonError> {
        legacy_amount(value, null, &mut budget()).map(|read| read.amount().to_string())
    }

    #[test]
    fn null_is_zero_only_where_the_caller_says_so() {
        for null in [Presence::Null, Presence::Present(&Value::Null)] {
            assert_eq!(read(null, NullMeans::Zero), Ok("0".into()));
            assert_eq!(
                read(null, NullMeans::Missing),
                Err(ValidationError::Null.into())
            );
        }
        assert_eq!(
            read(Presence::Absent, NullMeans::Zero),
            Err(ValidationError::Missing.into())
        );
    }

    #[test]
    fn whole_numbers_keep_every_digit_and_a_float_is_marked() {
        for (value, amount, format) in [
            (
                json!(9_007_199_254_740_993_u64),
                "9007199254740993",
                LegacyFormat::PlainText,
            ),
            (json!("5.50"), "5.50", LegacyFormat::PlainText),
            (json!(0.1), "0.1", LegacyFormat::PrintedFloat),
        ] {
            let read = legacy_amount(Presence::Present(&value), NullMeans::Missing, &mut budget());
            let read = read.expect("an amount");
            assert_eq!(
                (read.amount().to_string().as_str(), read.format()),
                (amount, format)
            );
        }
        for wrong in [json!(true), json!([]), json!("")] {
            assert!(read(Presence::Present(&wrong), NullMeans::Zero).is_err());
        }
    }
}

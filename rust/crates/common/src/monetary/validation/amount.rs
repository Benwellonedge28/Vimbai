//! Admitting an amount from outside.

use serde_json::Value;

use super::fits_places;
use crate::errors::{CommonError, ConversionError, ValidationError};
use crate::monetary::representation::read_amount;
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;
use crate::Money;

/// What the caller accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmountRule {
    pub negative_allowed: bool,
    /// The most decimal places the value may need. `None` accepts any number.
    pub places: Option<Scale>,
}

/// Read an amount from a JSON field. Absent, null, unreadable and not allowed are four different errors, and none of them
/// becomes nothing.
///
/// Text and whole numbers are accepted. A JSON number with a fraction or an exponent is refused, because it has already been
/// through a float.
pub fn admit_amount(
    field: Option<&Value>,
    rule: &AmountRule,
    budget: &mut WorkBudget,
) -> Result<Money, CommonError> {
    let amount = match field {
        None => return Err(ValidationError::Missing.into()),
        Some(Value::Null) => return Err(ValidationError::Null.into()),
        Some(Value::String(text)) => read_amount(text, budget)?,
        Some(Value::Number(number)) if number.is_i64() || number.is_u64() => {
            read_amount(&number.to_string(), budget)?
        }
        Some(_) => return Err(ValidationError::Malformed.into()),
    };
    if amount.is_negative() && !rule.negative_allowed {
        return Err(ValidationError::OutOfRange.into());
    }
    match rule.places {
        Some(places) if !fits_places(&amount, places, budget)? => {
            Err(ConversionError::Inexact.into())
        }
        _ => Ok(amount),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::WorkCost;
    use serde_json::json;

    fn admit(field: Option<Value>) -> Result<String, CommonError> {
        let rule = AmountRule {
            negative_allowed: false,
            places: Some(Scale::new(2)),
        };
        let mut budget = WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        });
        admit_amount(field.as_ref(), &rule, &mut budget).map(|amount| amount.to_string())
    }

    #[test]
    fn each_way_of_being_wrong_has_its_own_error() {
        assert_eq!(admit(None), Err(ValidationError::Missing.into()));
        assert_eq!(admit(Some(json!(null))), Err(ValidationError::Null.into()));
        for wrong in [json!(12.5), json!(1e30), json!(true), json!(["5"])] {
            assert_eq!(
                admit(Some(wrong.clone())),
                Err(ValidationError::Malformed.into()),
                "{wrong}"
            );
        }
        assert!(admit(Some(json!(""))).is_err());
        assert_eq!(
            admit(Some(json!("-5"))),
            Err(ValidationError::OutOfRange.into())
        );
        assert_eq!(
            admit(Some(json!("5.001"))),
            Err(ConversionError::Inexact.into())
        );
    }

    #[test]
    fn text_and_whole_numbers_keep_every_digit() {
        let long = "12345678901234567890123.45";
        assert_eq!(admit(Some(json!(long))), Ok(long.into()));
        assert_eq!(
            admit(Some(json!(u64::MAX))),
            Ok("18446744073709551615".into())
        );
        assert_eq!(admit(Some(json!("5.100"))), Ok("5.100".into()));
    }
}

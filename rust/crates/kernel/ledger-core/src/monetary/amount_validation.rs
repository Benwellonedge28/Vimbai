//! Reading an amount someone sent: text with an exact decimal, a missing amount, or something else. Missing is not zero, zero is not
//! missing, and a JSON number, which may already have lost digits, is refused rather than trusted.

use serde_json::Value;
use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::foundation::types::Figure;

pub fn read_amount(value: Option<&Value>) -> Result<Figure, LedgerError> {
    match value {
        None | Some(Value::Null) => Ok(Figure::Absent),
        Some(Value::String(text)) => {
            Money::parse(text)
                .map(Figure::Known)
                .map_err(|_| LedgerError::Unreadable {
                    what: "an exact decimal amount",
                    said: String::new(),
                })
        }
        Some(_) => Err(LedgerError::Unreadable {
            what: "an amount written as text",
            said: String::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn missing_zero_and_a_json_number_are_three_different_answers() {
        assert_eq!(read_amount(None), Ok(Figure::Absent));
        assert_eq!(
            read_amount(Some(&json!("0"))),
            Ok(Figure::Known(Money::zero()))
        );
        assert!(read_amount(Some(&json!(0.1))).is_err());
        assert!(read_amount(Some(&json!("ten"))).is_err());
    }
}

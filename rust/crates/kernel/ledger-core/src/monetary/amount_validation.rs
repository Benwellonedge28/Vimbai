//! Reading an amount someone sent: text with an exact decimal, a missing amount, or something else. Missing is not zero, zero is not
//! missing, and a JSON number, which may already have lost digits, is refused rather than trusted.

use serde_json::Value;
use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::foundation::types::Figure;

/// Plain decimal text only: an optional minus, ASCII digits, and at most one point with digits after it. Common's reader is more
/// forgiving (it trims spaces and takes exponents), so the ledger checks the text itself before it reads an amount.
pub fn is_plain_decimal(text: &str) -> bool {
    let body = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match body.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (body, None),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    digits(whole) && fraction.is_none_or(digits)
}

pub fn read_amount(value: Option<&Value>) -> Result<Figure, LedgerError> {
    match value {
        None | Some(Value::Null) => Ok(Figure::Absent),
        Some(Value::String(text)) if is_plain_decimal(text) => Money::parse(text)
            .map(Figure::Known)
            .map_err(|_| LedgerError::Unreadable {
                what: "an exact decimal amount",
                said: String::new(),
            }),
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
        assert!(read_amount(Some(&json!("1e3"))).is_err());
        assert!(read_amount(Some(&json!(" 5"))).is_err());
        assert!(read_amount(Some(&json!("ten"))).is_err());
    }
}

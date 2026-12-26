//! How a calculator reads what it is asked and writes its answer.
//!
//! An amount leaves as text with a fixed number of places, never as a JSON number, so that no digit is lost on the way. A
//! figure that cannot be worked out is null, and one that cannot be right is refused by name.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::Money;

/// The question, field by field. A field that is missing or cannot be read is an error.
pub fn read<T: DeserializeOwned>(payload: &Value) -> Result<T, String> {
    T::deserialize(payload).map_err(|error| format!("invalid request: {error}"))
}

/// An amount in an answer, with so many decimal places.
pub fn text(amount: &Money, places: i64) -> Value {
    Value::String(amount.to_fixed(places))
}

/// The same, or null when it could not be worked out.
pub fn text_or_null(amount: Option<&Money>, places: i64) -> Value {
    amount.map_or(Value::Null, |amount| text(amount, places))
}

/// An amount in an answer as it was sent.
pub fn as_sent(amount: &Money) -> Value {
    Value::String(amount.to_every_place())
}

/// `part` as hundredths of `whole`, or nothing when there is no whole.
pub fn percent(part: &Money, whole: &Money) -> Option<Money> {
    ratio(&part.times(&Money::from_i64(100)), whole)
}

/// How many times `whole` goes into `part`, or nothing when there is no whole.
pub fn ratio(part: &Money, whole: &Money) -> Option<Money> {
    (!whole.is_zero()).then(|| part.over(whole))
}

/// So many hundredths.
pub fn hundredths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(100))
}

pub fn above_zero(amount: &Money, name: &str) -> Result<(), String> {
    if *amount > Money::zero() {
        Ok(())
    } else {
        Err(format!("{name} is needed and must be above zero"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use serde_json::json;

    #[derive(Debug, Deserialize)]
    struct Asked {
        amount: Money,
    }

    #[test]
    fn a_question_is_read_whole_or_refused() {
        let asked: Asked = read(&json!({ "amount": "12345678901234567890.05" })).unwrap();
        assert_eq!(as_sent(&asked.amount), "12345678901234567890.05");
        assert!(read::<Asked>(&json!({ "amount": "twelve" })).is_err());
        assert!(read::<Asked>(&json!({})).unwrap_err().contains("amount"));
    }

    #[test]
    fn a_part_of_nothing_is_no_figure() {
        let (one, three) = (Money::from_i64(1), Money::from_i64(3));
        assert_eq!(text_or_null(percent(&one, &three).as_ref(), 2), "33.33");
        assert_eq!(text_or_null(ratio(&one, &three).as_ref(), 4), "0.3333");
        assert!(text_or_null(ratio(&one, &Money::zero()).as_ref(), 4).is_null());
        assert!(above_zero(&hundredths(1), "rate").is_ok());
        assert!(above_zero(&Money::zero(), "rate")
            .unwrap_err()
            .contains("rate"));
    }
}

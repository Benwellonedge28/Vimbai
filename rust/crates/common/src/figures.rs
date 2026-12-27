//! How a calculator reads what it is asked and writes its answer.
//!
//! An amount leaves as text with a fixed number of places, never as a JSON number, so that no digit is lost on the way. A
//! figure that cannot be worked out is null, and one that cannot be right is refused by name.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::money::amount_of;
use crate::Money;

/// The question, field by field. A field that is missing or cannot be read is an error.
pub fn read<T: DeserializeOwned>(payload: &Value) -> Result<T, String> {
    T::deserialize(payload).map_err(|error| format!("invalid request: {error}"))
}

/// A figure the answer cannot do without. One that was not sent, or cannot be read, is refused by name.
pub fn needed(from: &Value, name: &str) -> Result<Money, String> {
    amount_of(from.get(name)).map_err(|why| format!("{name}: {why}"))
}

/// A figure that may be left out, and then there is none of it: a cost nobody had. One that cannot be read is refused.
pub fn or_nothing(from: &Value, name: &str) -> Result<Money, String> {
    match from.get(name) {
        None | Some(Value::Null) => Ok(Money::zero()),
        _ => needed(from, name),
    }
}

/// An amount in an answer, with so many decimal places.
pub fn text(amount: &Money, places: i64) -> Value {
    Value::String(amount.to_fixed(places))
}

/// The same, or null when it could not be worked out.
pub fn text_or_null(amount: Option<&Money>, places: i64) -> Value {
    amount.map_or(Value::Null, |amount| text(amount, places))
}

/// An amount in an answer as it was sent: every digit it has, and never fewer than two decimal places.
pub fn as_sent(amount: &Money) -> Value {
    Value::String(amount.to_every_place())
}

/// The lines of a statement by name, and the names of those that were needed and are not there.
pub struct Lines<'a> {
    pub lines: &'a Map<String, Value>,
    pub missing: Vec<String>,
}

impl<'a> Lines<'a> {
    pub fn of(lines: &'a Map<String, Value>) -> Self {
        Self {
            lines,
            missing: Vec::new(),
        }
    }

    /// One line; nothing when it was not sent. One that cannot be read is refused.
    pub fn read(&self, name: &str) -> Result<Option<Money>, String> {
        match self.lines.get(name) {
            None | Some(Value::Null) => Ok(None),
            sent => amount_of(sent)
                .map(Some)
                .map_err(|why| format!("{name}: {why}")),
        }
    }

    /// The same, and it is noted when it is not there.
    pub fn need(&mut self, name: &str) -> Result<Option<Money>, String> {
        let line = self.read(name)?;
        if line.is_none() {
            self.missing.push(name.to_string());
        }
        Ok(line)
    }
}

/// `part` as hundredths of `whole`, or nothing when there is no whole.
pub fn percent(part: &Money, whole: &Money) -> Option<Money> {
    ratio(&part.times(&Money::from_i64(100)), whole)
}

/// How many times `whole` goes into `part`, or nothing when there is no whole.
pub fn ratio(part: &Money, whole: &Money) -> Option<Money> {
    (!whole.is_zero()).then(|| part.over(whole))
}

/// How many of a number of things, as hundredths of them with two places; null when there are none.
pub fn percent_of_count(part: usize, whole: usize) -> Value {
    let count = |of: usize| Money::from_u64(of as u64);
    text_or_null(percent(&count(part), &count(whole)).as_ref(), 2)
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

/// A part of one is from 0 to 1, a percentage from 0 to 100.
pub fn from_zero_to(amount: &Money, most: i64, name: &str) -> Result<(), String> {
    if amount.is_negative() || *amount > Money::from_i64(most) {
        Err(format!("{name} has to be from 0 to {most}"))
    } else {
        Ok(())
    }
}

pub fn not_below_zero(amount: &Money, name: &str) -> Result<(), String> {
    if amount.is_negative() {
        Err(format!("{name} cannot be below zero"))
    } else {
        Ok(())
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
    fn a_figure_left_out_is_refused_unless_none_was_meant() {
        let sent = json!({ "price": "12.50", "cost": null, "fee": "some" });
        assert_eq!(
            needed(&sent, "price").as_ref().map(as_sent),
            Ok(json!("12.50"))
        );
        for missing in ["cost", "margin"] {
            let why = needed(&sent, missing).unwrap_err();
            assert_eq!(why, format!("{missing}: it was not sent"));
            assert_eq!(or_nothing(&sent, missing), Ok(Money::zero()));
        }
        assert!(or_nothing(&sent, "fee").unwrap_err().starts_with("fee: "));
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

    #[test]
    fn a_part_is_never_more_than_the_whole() {
        let one = Money::from_i64(1);
        assert!(from_zero_to(&Money::zero(), 1, "progress").is_ok());
        assert!(from_zero_to(&one, 1, "progress").is_ok());
        let more = from_zero_to(&one.plus(&hundredths(1)), 1, "progress");
        assert_eq!(more, Err("progress has to be from 0 to 1".to_string()));
        assert!(from_zero_to(&one.negate(), 100, "share").is_err());
        assert!(not_below_zero(&Money::zero(), "price").is_ok());
        let below = not_below_zero(&one.negate(), "price");
        assert_eq!(below, Err("price cannot be below zero".to_string()));
    }

    #[test]
    fn a_line_that_was_needed_and_is_not_there_is_named() {
        let sent = json!({ "cash": "5.005", "stock": null, "debt": "some" });
        let mut lines = Lines::of(sent.as_object().unwrap());
        assert_eq!(
            lines.need("cash").unwrap().as_ref().map(as_sent),
            Some(json!("5.005"))
        );
        assert_eq!(lines.need("stock"), Ok(None));
        assert_eq!(lines.read("revenue"), Ok(None));
        assert_eq!(lines.missing, ["stock"]);
        assert!(lines.need("debt").unwrap_err().starts_with("debt: "));
    }
}

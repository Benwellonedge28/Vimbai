//! A template's inputs: given, given as zero, not given, or not applicable to this template. A zero is an answer; an absent amount is
//! a question still open.

use serde_json::Value;
use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Given(Money),
    Absent,
    NotApplicable,
    Unreadable(String),
}

pub fn amount(inputs: &Value) -> Input {
    match inputs.get("amount") {
        None | Some(Value::Null) => Input::Absent,
        Some(Value::String(text)) if text == "n/a" => Input::NotApplicable,
        Some(Value::String(text)) => Money::parse(text)
            .map(Input::Given)
            .unwrap_or_else(|_| Input::Unreadable(text.clone())),
        Some(Value::Number(number)) => Money::parse(&number.to_string())
            .map(Input::Given)
            .unwrap_or_else(|_| Input::Unreadable(number.to_string())),
        Some(other) => Input::Unreadable(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn zero_absent_and_not_applicable_are_three_answers() {
        assert_eq!(amount(&json!({"amount": "0"})), Input::Given(Money::zero()));
        assert_eq!(amount(&json!({})), Input::Absent);
        assert_eq!(amount(&json!({"amount": "n/a"})), Input::NotApplicable);
        assert!(matches!(
            amount(&json!({"amount": "ten"})),
            Input::Unreadable(_)
        ));
    }
}

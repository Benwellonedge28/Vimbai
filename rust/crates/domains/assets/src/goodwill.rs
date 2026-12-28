//! Whether a part of the business is worth less than the books say, and what goodwill loses by it.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, read, text};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Unit {
    #[serde(default)]
    name: String,
    carrying_value: Money,
    fair_value: Option<Money>,
    value_in_use: Option<Money>,
    #[serde(default)]
    goodwill_allocated: Money,
}

impl Unit {
    /// The higher of the two unless one is asked for. A figure the test needs and nobody sent is refused by name: it was
    /// zero until 2026-12-27, and then all the goodwill was lost.
    fn recoverable(&self, method: &str) -> Result<&Money, String> {
        let fair = self.fair_value.as_ref();
        let use_ = self.value_in_use.as_ref();
        match method {
            "fair_value_only" => fair.ok_or("fair_value is needed for fair_value_only".to_string()),
            "viu_only" => use_.ok_or("value_in_use is needed for viu_only".to_string()),
            "" | "higher_of" | "both" => match (fair, use_) {
                (Some(fair), Some(use_)) => Ok(fair.max(use_)),
                // one that is high enough by itself settles it
                (Some(one), None) | (None, Some(one)) if *one >= self.carrying_value => Ok(one),
                (None, _) => Err("fair_value is needed for higher_of".to_string()),
                (_, None) => Err("value_in_use is needed for higher_of".to_string()),
            },
            other => Err(format!(
                "Unknown test_method '{other}': use higher_of, fair_value_only or viu_only"
            )),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    company_id: String,
    fiscal_year: i64,
    cgu: Unit,
    #[serde(default)]
    test_method: String,
}

/// The loss comes off goodwill first, and the rest off the other assets.
pub fn impairment_test_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Request = read(payload)?;
    let unit = &sent.cgu;
    not_below_zero(&unit.goodwill_allocated, "goodwill_allocated")?;
    let recoverable = unit.recoverable(&sent.test_method)?;
    let loss = unit.carrying_value.minus(recoverable).max_zero();
    let of_goodwill = loss.clone().min(unit.goodwill_allocated.clone());
    let method = if sent.test_method.is_empty() {
        "higher_of"
    } else {
        &sent.test_method
    };
    Ok(json!({
        "company_id": sent.company_id,
        "fiscal_year": sent.fiscal_year,
        "cgu_name": unit.name,
        "carrying_value": as_sent(&unit.carrying_value),
        "recoverable_amount": as_sent(recoverable),
        "impairment_loss": text(&loss, 2),
        "goodwill_impaired": text(&of_goodwill, 2),
        "other_assets_impaired": text(&loss.minus(&of_goodwill), 2),
        "test_method": method,
        "is_impaired": loss > Money::zero(),
        "post_impairment_carrying": text(&unit.carrying_value.minus(&loss), 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(method: &str, fair: Value, in_use: Value) -> Result<Value, String> {
        impairment_test_from_json(&json!({
            "company_id": "c", "fiscal_year": 2026, "test_method": method,
            "cgu": {"carrying_value": 1000, "fair_value": fair, "value_in_use": in_use, "goodwill_allocated": 200}
        }))
    }

    #[test]
    fn the_loss_comes_off_goodwill_first() {
        let answer = ask("", json!(700), json!(750)).unwrap();
        assert_eq!(answer["test_method"], json!("higher_of"));
        assert_eq!(answer["impairment_loss"], json!("250.00"));
        assert_eq!(answer["goodwill_impaired"], json!("200.00"));
        assert_eq!(answer["other_assets_impaired"], json!("50.00"));
        assert_eq!(answer["post_impairment_carrying"], json!("750.00"));
        assert_eq!(answer["is_impaired"], json!(true));
    }

    #[test]
    fn one_of_the_two_can_be_asked_for() {
        assert_eq!(
            ask("fair_value_only", json!(700), json!(750)).unwrap()["impairment_loss"],
            json!("300.00")
        );
        assert_eq!(
            ask("viu_only", json!(700), json!(1200)).unwrap()["is_impaired"],
            json!(false)
        );
        assert!(ask("market", json!(700), json!(750)).is_err());
    }

    #[test]
    fn a_figure_nobody_sent_is_not_a_loss() {
        assert!(ask("viu_only", json!(700), Value::Null)
            .unwrap_err()
            .contains("value_in_use"));
        assert!(ask("", json!(700), Value::Null)
            .unwrap_err()
            .contains("value_in_use"));
        // worth enough by one of them, so the other cannot change the answer
        assert_eq!(
            ask("", json!(1000), Value::Null).unwrap()["impairment_loss"],
            json!("0.00")
        );
    }
}

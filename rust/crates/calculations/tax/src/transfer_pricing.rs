//! tax-service `/transfer-pricing`: a price between related companies against what others pay.
//!
//! Until 2026-12-26 there were two of these. Without anything to compare with, one compared with zero and the other with the
//! price itself, and so called it in order.

use serde::Serialize;
use serde_json::{json, Map, Value};
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{figure, hundredths};

#[derive(Debug, Clone, Serialize)]
pub struct TransferPricingResult {
    #[serde(serialize_with = "two_places")]
    pub arm_length_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub adjustment_required: Money,
    pub method_used: String,
    #[serde(serialize_with = "two_places")]
    pub range_low: Money,
    #[serde(serialize_with = "two_places")]
    pub range_high: Money,
    pub compliance_status: String,
}

/// The price against the average of what others pay, or nothing when there is nothing to compare with.
pub fn transfer_pricing(
    transaction_amount: &Money,
    prices: &[Money],
) -> Option<TransferPricingResult> {
    if prices.is_empty() {
        return None;
    }
    let average = Money::sum(prices).over(&Money::from_u64(prices.len() as u64));
    let adjustment = transaction_amount.minus(&average);
    let status = if adjustment.abs() < average.times(&hundredths(5)) {
        "compliant"
    } else {
        "review_required"
    };
    Some(TransferPricingResult {
        method_used: "Comparable Uncontrolled Price".to_string(),
        range_low: average.times(&hundredths(90)).round(2),
        range_high: average.times(&hundredths(110)).round(2),
        compliance_status: status.to_string(),
        arm_length_amount: average.round(2),
        adjustment_required: adjustment.round(2),
    })
}

/// `POST /transfer-pricing`. Every row of `comparable_data` has to have a price.
pub fn assess(payload: &Value) -> Result<Value, String> {
    let transaction = figure(payload, "transaction_amount")?;
    let rows = payload.get("comparable_data").and_then(Value::as_array);
    let mut prices = Vec::new();
    for row in rows.into_iter().flatten() {
        if row.get("price").is_none_or(Value::is_null) {
            return Err("comparable_data: a row has no price".to_string());
        }
        prices.push(figure(row, "price")?);
    }
    let mut out = Map::new();
    for key in ["company_id", "transaction_id"] {
        if let Some(value) = payload.get(key) {
            out.insert(key.into(), value.clone());
        }
    }
    let answer = match transfer_pricing(&transaction, &prices) {
        Some(result) => serde_json::to_value(result).map_err(|error| error.to_string())?,
        None => json!({
            "arm_length_amount": null,
            "adjustment_required": null,
            "method_used": "Comparable Uncontrolled Price",
            "range_low": null,
            "range_high": null,
            "compliance_status": "nothing_to_compare_with",
        }),
    };
    if let Value::Object(answer) = answer {
        out.extend(answer);
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(amount: &str, comparable_data: Value) -> Result<Value, String> {
        assess(&json!({
            "company_id": "c-1", "transaction_amount": amount, "comparable_data": comparable_data
        }))
    }

    #[test]
    fn within_five_percent_is_compliant() {
        let out = asked("102000", json!([{"price": 100000}, {"price": "100000.00"}])).unwrap();
        assert_eq!(out["arm_length_amount"], "100000.00");
        assert_eq!(out["adjustment_required"], "2000.00");
        assert_eq!(out["compliance_status"], "compliant");
        assert_eq!(out["range_low"], "90000.00");
        assert_eq!(out["range_high"], "110000.00");
    }

    #[test]
    fn a_large_difference_requires_review() {
        let out = asked(
            "1200000",
            json!([{"price": 1000000.0}, {"price": 1050000.0}]),
        )
        .unwrap();
        assert_eq!(out["arm_length_amount"], "1025000.00");
        assert_eq!(out["adjustment_required"], "175000.00");
        assert_eq!(out["compliance_status"], "review_required");
    }

    #[test]
    fn with_nothing_to_compare_with_it_says_so() {
        let out = asked("500000", json!([])).unwrap();
        assert_eq!(out["arm_length_amount"], Value::Null);
        assert_eq!(out["adjustment_required"], Value::Null);
        assert_eq!(out["compliance_status"], "nothing_to_compare_with");
    }

    #[test]
    fn a_row_without_a_price_is_refused() {
        assert!(asked("120000", json!([{"name": "Other"}])).is_err());
    }
}

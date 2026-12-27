//! Operational risk, as the service assessed it.
//!
//! The loss distribution is the simple shape the service used, not a fitted one: value at risk is
//! the largest single loss times 2.5, and the capital has to cover it. The risk-weighted assets are
//! 12.5 times the capital, as under Basel; until 2026-12-26 that figure was called the capital.
//!
//! A key risk indicator is graded by its green and amber thresholds only; the red threshold is
//! carried in the request but never consulted, which is what the Python did.

use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::{figure, millionths};

/// `POST /assess` of the operational risk service.
pub fn assess(payload: &Value) -> Result<Value, String> {
    let losses = payload
        .get("loss_events")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let kris = payload
        .get("kris")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut amounts = Vec::with_capacity(losses.len());
    for event in &losses {
        amounts.push(figure(event, "loss_amount").map_err(|why| format!("loss_events: {why}"))?);
    }
    let total = Money::sum(&amounts);
    let average = total.over(&Money::from_u64(amounts.len() as u64));
    let max = amounts.iter().max().cloned().unwrap_or_default().max_zero();

    let var_99_9 = max.times(&millionths(2_500_000));
    // the capital has to cover that loss; the assets it stands for are 12.5 times as much
    let risk_weighted_assets = var_99_9.times(&millionths(12_500_000));

    let mut kri_status = Map::new();
    let mut reds = 0u32;
    for kri in &kris {
        let name = kri
            .get("indicator_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let read = |key| figure(kri, key).map_err(|why| format!("{name}: {why}"));
        let (green, amber) = (read("threshold_green")?, read("threshold_amber")?);
        let current = match kri.get("current_value") {
            None | Some(Value::Null) => None,
            Some(_) => Some(read("current_value")?),
        };
        let status = if current.is_none() {
            "NOT_SENT"
        } else if current <= Some(green) {
            "GREEN"
        } else if current <= Some(amber) {
            "AMBER"
        } else {
            reds += 1;
            "RED"
        };
        kri_status.insert(name, Value::String(status.to_string()));
    }

    let rating = if reds == 0 {
        "LOW"
    } else if reds <= 2 {
        "MEDIUM"
    } else {
        "HIGH"
    };

    let mut out = Map::new();
    out.insert(
        "company_id".into(),
        payload.get("company_id").cloned().unwrap_or(Value::Null),
    );
    out.insert("total_losses".into(), json!(total.to_fixed(2)));
    out.insert("average_loss".into(), json!(average.to_fixed(2)));
    out.insert("max_loss".into(), json!(max.to_fixed(2)));
    out.insert("loss_count".into(), json!(amounts.len()));
    out.insert("var_99_9".into(), json!(var_99_9.to_fixed(2)));
    out.insert("regulatory_capital".into(), json!(var_99_9.to_fixed(2)));
    out.insert(
        "risk_weighted_assets".into(),
        json!(risk_weighted_assets.to_fixed(2)),
    );
    out.insert("kri_status".into(), Value::Object(kri_status));
    out.insert("risk_rating".into(), Value::String(rating.to_string()));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_with_no_losses_has_no_capital_requirement() {
        let out = assess(&json!({"company_id": "c-1", "loss_events": [], "kris": []})).unwrap();
        assert_eq!(out["total_losses"], "0.00");
        assert_eq!(out["max_loss"], "0.00");
        assert_eq!(out["regulatory_capital"], "0.00");
        assert_eq!(out["risk_rating"], json!("LOW"));
    }

    #[test]
    fn the_red_threshold_is_carried_but_not_used() {
        // current sits above amber but the indicator is still graded by the amber line only
        let out = assess(&json!({
            "company_id": "c-1",
            "loss_events": [],
            "kris": [{
                "indicator_name": "Downtime", "current_value": 15.0,
                "threshold_green": 5.0, "threshold_amber": 10.0, "threshold_red": 12.0
            }]
        }))
        .unwrap();
        assert_eq!(out["kri_status"]["Downtime"], json!("RED"));
        assert_eq!(out["risk_rating"], json!("MEDIUM"));
    }

    #[test]
    fn three_red_indicators_raise_the_rating() {
        let mut kris = Vec::new();
        for name in ["a", "b", "c"] {
            kris.push(json!({
                "indicator_name": name, "current_value": 99.0,
                "threshold_green": 1.0, "threshold_amber": 2.0, "threshold_red": 3.0
            }));
        }
        let out = assess(&json!({"company_id": "c-1", "loss_events": [], "kris": kris})).unwrap();
        assert_eq!(out["risk_rating"], json!("HIGH"));
    }

    #[test]
    fn capital_covers_the_largest_loss_and_the_weighted_assets_are_more() {
        let out = assess(&json!({
            "company_id": "c-1",
            "loss_events": [{"loss_amount": 1000.0}, {"loss_amount": 400.0}],
            "kris": []
        }))
        .unwrap();
        assert_eq!(out["var_99_9"], "2500.00");
        assert_eq!(out["regulatory_capital"], "2500.00");
        assert_eq!(out["risk_weighted_assets"], "31250.00");
        assert_eq!(out["average_loss"], "700.00");
    }

    #[test]
    fn an_indicator_without_a_value_is_not_green_and_an_unreadable_loss_is_refused() {
        let mut asked = json!({"company_id": "c-1", "kris": [
            {"indicator_name": "Downtime", "threshold_green": 5, "threshold_amber": 10}
        ]});
        let out = assess(&asked).unwrap();
        assert_eq!(out["kri_status"]["Downtime"], "NOT_SENT");
        asked["loss_events"] = json!([{"loss_amount": "12,000"}]);
        assert!(assess(&asked).unwrap_err().contains("loss_amount"));
    }

    #[test]
    fn a_loss_without_an_amount_is_refused_and_not_free() {
        let asked = json!({"loss_events": [{"loss_amount": "5"}, {"event": "fire"}]});
        assert!(assess(&asked).unwrap_err().contains("loss_amount"));
    }
}

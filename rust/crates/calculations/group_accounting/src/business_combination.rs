//! Business combination: purchase price allocation and goodwill.
//!
//! Only assets typed `tangible` or `intangible` count towards identifiable assets, and liabilities
//! are summed as absolute values - so a liability entered as a positive number and one entered as a
//! negative both reduce net assets. `acquisition_costs` is reported but never deducted from goodwill,
//! which is the opposite of IFRS 3 for transaction costs; the figure is carried, not applied.
//!
//! Goodwill sits in consideration, so a bargain purchase is computed separately as net assets above
//! consideration rather than as negative goodwill. `goodwill_recognized` suppresses the goodwill line
//! from the allocation without changing the reported goodwill figure.
//!
//! The allocation percentage divides by total assets with a floor of 1, so an empty entity does not
//! produce infinities.

use serde_json::{json, Map, Value};
use vimbai_common::figures::{needed, or_nothing};
use vimbai_common::Money;

use crate::combination::allocation_pct;
use crate::consolidation::shown;

/// `POST /acquire`.
pub fn acquire(payload: &Value) -> Result<Value, String> {
    let assets = payload
        .get("identifiable_assets")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let kind_of = |asset: &Value| {
        asset
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };

    let mut total_assets = Money::zero();
    let mut total_liabilities = Money::zero();
    let mut values = Vec::with_capacity(assets.len());
    for asset in &assets {
        let value = needed(asset, "fair_value")?;
        match kind_of(asset).as_str() {
            "tangible" | "intangible" => total_assets = total_assets.plus(&value),
            "liability" => total_liabilities = total_liabilities.plus(&value.abs()),
            _ => {}
        }
        values.push(value);
    }
    let net_identifiable = total_assets.minus(&total_liabilities);

    let purchase_price = needed(payload, "purchase_price")?;
    let contingent = or_nothing(payload, "contingent_consideration")?;
    let nci = or_nothing(payload, "non_controlling_interest")?;
    let costs = or_nothing(payload, "acquisition_costs")?;
    let consideration = purchase_price.plus(&contingent).plus(&nci);
    let goodwill = consideration.minus(&net_identifiable);
    let bargain = goodwill.negate().max_zero();
    let recognize_goodwill = payload
        .get("goodwill_recognized")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let mut allocation: Vec<Value> = assets
        .iter()
        .zip(&values)
        .map(|(asset, value)| {
            json!({
                "asset": asset.get("name").cloned().unwrap_or(Value::Null),
                "type": kind_of(asset),
                "fair_value": shown(value),
                "allocation_pct": allocation_pct(value, &total_assets),
            })
        })
        .collect();
    if goodwill > Money::zero() && recognize_goodwill {
        allocation.push(json!({
            "asset": "Goodwill",
            "type": "intangible",
            "fair_value": shown(&goodwill),
            "allocation_pct": "0.0",
        }));
    }
    if bargain > Money::zero() {
        allocation.push(json!({
            "asset": "Bargain Purchase Gain",
            "type": "income",
            "fair_value": shown(&bargain),
            "allocation_pct": "0.0",
        }));
    }

    let mut out = Map::new();
    for key in ["company_id", "acquirer", "acquiree"] {
        out.insert(key.into(), payload.get(key).cloned().unwrap_or(Value::Null));
    }
    out.insert("purchase_price".into(), shown(&purchase_price));
    out.insert("total_identifiable_assets".into(), shown(&total_assets));
    out.insert(
        "total_identifiable_liabilities".into(),
        shown(&total_liabilities),
    );
    out.insert("net_identifiable_assets".into(), shown(&net_identifiable));
    out.insert("goodwill".into(), shown(&goodwill));
    out.insert("bargain_purchase".into(), shown(&bargain));
    out.insert("contingent_consideration".into(), shown(&contingent));
    out.insert("acquisition_costs".into(), shown(&costs));
    out.insert("non_controlling_interest".into(), shown(&nci));
    out.insert("purchase_price_allocation".into(), Value::Array(allocation));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deal() -> Value {
        json!({
            "company_id": "c-1", "acquirer": "Vimbai Ltd", "acquiree": "Beta",
            "purchase_price": 5_000_000.0, "goodwill_recognized": true,
            "identifiable_assets": [
                {"name": "Plant", "type": "tangible", "fair_value": 3_000_000.0},
                {"name": "Brand", "type": "intangible", "fair_value": 1_200_000.0},
                {"name": "Loan", "type": "liability", "fair_value": -800_000.0}
            ],
            "contingent_consideration": 200_000.0,
            "acquisition_costs": 50_000.0,
            "non_controlling_interest": 100_000.0
        })
    }

    #[test]
    fn liabilities_enter_as_absolute_values() {
        let out = acquire(&deal()).unwrap();
        assert_eq!(out["total_identifiable_assets"], "4200000.00");
        assert_eq!(out["total_identifiable_liabilities"], "800000.00");
        assert_eq!(out["net_identifiable_assets"], "3400000.00");
    }

    #[test]
    fn goodwill_counts_contingent_consideration_and_the_minority_stake() {
        let out = acquire(&deal()).unwrap();
        // 5.0m + 0.2m + 0.1m - 3.4m
        assert_eq!(out["goodwill"], "1900000.00");
        assert_eq!(out["bargain_purchase"], "0.00");
    }

    #[test]
    fn acquisition_costs_are_reported_but_not_deducted_from_goodwill() {
        let out = acquire(&deal()).unwrap();
        assert_eq!(out["acquisition_costs"], "50000.00");
        assert_eq!(out["goodwill"], "1900000.00");
    }

    #[test]
    fn a_cheap_purchase_reports_a_gain_instead_of_negative_goodwill() {
        let mut payload = deal();
        payload["purchase_price"] = json!(1_000_000.0);
        payload["contingent_consideration"] = json!(0.0);
        payload["non_controlling_interest"] = json!(0.0);
        let out = acquire(&payload).unwrap();
        assert_eq!(out["goodwill"], "-2400000.00");
        assert_eq!(out["bargain_purchase"], "2400000.00");
    }

    #[test]
    fn withholding_goodwill_removes_the_line_not_the_figure() {
        let mut payload = deal();
        payload["goodwill_recognized"] = json!(false);
        let out = acquire(&payload).unwrap();
        assert_eq!(out["goodwill"], "1900000.00");
        assert!(out["purchase_price_allocation"]
            .as_array()
            .unwrap()
            .iter()
            .all(|line| line["asset"] != "Goodwill"));
    }

    #[test]
    fn a_large_deal_keeps_its_cent_and_an_unreadable_amount_is_refused() {
        let mut payload = deal();
        payload["purchase_price"] = json!("123456789012345678901.23");
        let out = acquire(&payload).unwrap();
        assert_eq!(out["goodwill"], "123456789012342578901.23");
        payload["identifiable_assets"][0]["fair_value"] = json!("3OOO");
        assert!(acquire(&payload).unwrap_err().contains("fair_value"));
    }

    #[test]
    fn a_purchase_without_its_price_is_refused() {
        let asked = json!({"identifiable_assets": [{"type": "tangible", "fair_value": "10"}]});
        assert!(acquire(&asked).unwrap_err().starts_with("purchase_price"));
        let asked = json!({"purchase_price": "10", "identifiable_assets": [{"type": "tangible"}]});
        assert!(acquire(&asked).unwrap_err().starts_with("fair_value"));
    }
}

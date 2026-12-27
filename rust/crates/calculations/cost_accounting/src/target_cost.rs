//! What something may cost, from the price it can be sold at.

use serde_json::{json, Value};
use vimbai_common::figures::{ratio, text, text_or_null};
use vimbai_common::money::amount_of;
use vimbai_common::Money;

fn money_of(value: Option<&Value>, name: &str) -> Result<Money, String> {
    match value {
        None | Some(Value::Null) => Err(format!("{name} is needed")),
        sent => amount_of(sent).map_err(|why| format!("{name}: {why}")),
    }
}

fn text_of<'a>(payload: &'a Value, key: &str) -> &'a str {
    payload.get(key).and_then(Value::as_str).unwrap_or("")
}

/// Components arrive either as an object of name to amount or as `[name, amount]`
/// pairs. The pairs form carries the caller's order explicitly, which is what the
/// service relied on when it built the list from a dict.
fn components_of(payload: &Value) -> Result<Vec<(String, Money)>, String> {
    let Some(components) = payload.get("component_costs") else {
        return Ok(Vec::new());
    };

    match components {
        Value::Object(map) => {
            let mut out = Vec::with_capacity(map.len());
            for (name, amount) in map {
                out.push((name.clone(), money_of(Some(amount), name)?));
            }
            Ok(out)
        }
        Value::Array(pairs) => {
            let mut out = Vec::with_capacity(pairs.len());
            for pair in pairs {
                let items = pair
                    .as_array()
                    .ok_or_else(|| "a component pair must be [name, amount]".to_string())?;
                let name = items
                    .first()
                    .and_then(Value::as_str)
                    .ok_or_else(|| "a component pair needs a name".to_string())?;
                out.push((name.to_string(), money_of(items.get(1), name)?));
            }
            Ok(out)
        }
        Value::Null => Ok(Vec::new()),
        other => Err(format!(
            "component_costs must be an object or pairs, found {other}"
        )),
    }
}

/// The price less the margin asked for, and how far today's cost is above that.
///
/// It is called feasible when no more than 30 hundredths of the cost has to go. Each component gives up the same part of its
/// cost, and nothing when the cost is low enough already.
pub fn evaluate(payload: &Value) -> Result<Value, String> {
    let sent = |name: &str| money_of(payload.get(name), name);
    let selling = sent("target_selling_price")?;
    let margin = sent("desired_profit_margin_pct")?;
    let current = sent("current_cost")?;
    let hundred = Money::from_i64(100);

    let target_profit = selling.times(&margin).over(&hundred).round(2);
    let target_cost = selling.minus(&target_profit).round(2);
    let reduction = current.minus(&target_cost);
    let part = ratio(&reduction, &current);
    let feasible = reduction.times(&hundred) <= current.times(&Money::from_i64(30));

    let components = components_of(payload)?;
    let total = Money::sum(components.iter().map(|(_, amount)| amount));
    let analysis: Vec<Value> = components
        .iter()
        .map(|(name, amount)| {
            let share = ratio(&amount.times(&hundred), &total);
            let less = ratio(&amount.times(&reduction.max_zero()), &current)
                .unwrap_or_default()
                .round(2);
            json!({
                "component": name,
                "current_cost": text(amount, 2),
                "proportion_of_total": text_or_null(share.as_ref(), 1),
                "suggested_reduction": text(&less, 2),
                "target_cost": text(&amount.minus(&less), 2),
            })
        })
        .collect();
    Ok(json!({
        "company_id": text_of(payload, "company_id"),
        "product_name": text_of(payload, "product_name"),
        "target_selling_price": text(&selling, 2),
        "desired_margin": text(&margin, 2),
        "target_profit": text(&target_profit, 2),
        "target_cost": text(&target_cost, 2),
        "current_cost": text(&current, 2),
        "cost_reduction_needed": text(&reduction, 2),
        "cost_reduction_pct": text_or_null(part.map(|part| part.times(&hundred)).as_ref(), 2),
        "feasible": feasible,
        "component_analysis": analysis,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(selling: &str, current: &str) -> Value {
        json!({
            "company_id": "c1",
            "product_name": "Widget",
            "target_selling_price": selling,
            "desired_profit_margin_pct": "20",
            "current_cost": current,
            "component_costs": {"parts": "60", "labour": "40"},
        })
    }

    #[test]
    fn a_target_cost_is_the_price_less_the_margin() {
        let out = evaluate(&payload("100", "120")).unwrap();
        assert_eq!(out["target_profit"], "20.00");
        assert_eq!(out["target_cost"], "80.00");
        assert_eq!(out["cost_reduction_needed"], "40.00");
        assert_eq!(out["cost_reduction_pct"], "33.33");
        // 40 is more than 30% of 120, so the target is out of reach
        assert_eq!(out["feasible"], false);
    }

    #[test]
    fn components_keep_their_share_of_a_large_total() {
        let out = evaluate(&json!({
            "company_id": "c1",
            "product_name": "Widget",
            "target_selling_price": "1000000000000000000000000",
            "desired_profit_margin_pct": "10",
            "current_cost": "900000000000000000000000",
            "component_costs": {"parts": "1", "labour": "2"},
        }))
        .unwrap();
        // 10^24 less a tenth of it, with every digit intact
        assert_eq!(out["target_profit"], "100000000000000000000000.00");
        assert_eq!(out["target_cost"], "900000000000000000000000.00");
        assert_eq!(out["cost_reduction_needed"], "0.00");
    }

    #[test]
    fn a_component_split_adds_back_to_the_whole() {
        let out = evaluate(&payload("100", "120")).unwrap();
        let parts: Vec<&str> = out["component_analysis"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["current_cost"].as_str().unwrap())
            .collect();
        assert_eq!(parts, vec!["60.00", "40.00"]);
        assert_eq!(out["component_analysis"][0]["proportion_of_total"], "60.0");
    }

    #[test]
    fn each_component_gives_up_the_same_part() {
        let out = evaluate(&payload("100", "120")).unwrap();
        // a third of each
        assert_eq!(out["component_analysis"][0]["suggested_reduction"], "20.00");
        assert_eq!(out["component_analysis"][1]["suggested_reduction"], "13.33");
        let cheap = evaluate(&payload("200", "120")).unwrap();
        assert_eq!(cheap["cost_reduction_needed"], "-40.00");
        assert_eq!(cheap["component_analysis"][0]["target_cost"], "60.00");
        assert_eq!(cheap["feasible"], true);
    }

    #[test]
    fn a_figure_nobody_sent_is_named() {
        let why = evaluate(&json!({"target_selling_price": 1, "current_cost": 1})).unwrap_err();
        assert!(why.contains("desired_profit_margin_pct"));
    }

    #[test]
    fn a_zero_current_cost_does_not_divide() {
        let out = evaluate(&payload("100", "0")).unwrap();
        assert_eq!(out["cost_reduction_pct"], Value::Null);
    }
}

#[cfg(test)]
mod pair_tests {
    use super::*;

    #[test]
    fn component_pairs_keep_their_order() {
        let out = evaluate(&json!({
            "company_id": "c1",
            "product_name": "Widget",
            "target_selling_price": "100",
            "desired_profit_margin_pct": "20",
            "current_cost": "120",
            "component_costs": [["materials", "60"], ["labour", "40"]],
        }))
        .unwrap();
        let names: Vec<&str> = out["component_analysis"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["component"].as_str().unwrap())
            .collect();
        assert_eq!(names, vec!["materials", "labour"]);
    }
}

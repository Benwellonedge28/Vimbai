//! What something did cost, and how far that is from the budget.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, percent, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Material {
    actual_quantity: Money,
    actual_price_per_unit: Money,
}

pub fn material_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Material = read(payload)?;
    Ok(json!({
        "actual_quantity": as_sent(&sent.actual_quantity),
        "actual_price_per_unit": as_sent(&sent.actual_price_per_unit),
        "actual_material_cost": text(&sent.actual_quantity.times(&sent.actual_price_per_unit), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Labour {
    actual_hours: Money,
    actual_rate_per_hour: Money,
}

pub fn labour_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Labour = read(payload)?;
    Ok(json!({
        "actual_hours": as_sent(&sent.actual_hours),
        "actual_rate_per_hour": as_sent(&sent.actual_rate_per_hour),
        "actual_labour_cost": text(&sent.actual_hours.times(&sent.actual_rate_per_hour), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Total {
    actual_direct_material: Money,
    actual_direct_labour: Money,
    actual_overhead: Money,
}

pub fn total_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Total = read(payload)?;
    let total = sent
        .actual_direct_material
        .plus(&sent.actual_direct_labour)
        .plus(&sent.actual_overhead);
    Ok(json!({
        "actual_direct_material": as_sent(&sent.actual_direct_material),
        "actual_direct_labour": as_sent(&sent.actual_direct_labour),
        "actual_overhead": as_sent(&sent.actual_overhead),
        "total_actual_cost": as_sent(&total),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Compared {
    actual_cost: Money,
    budgeted_cost: Money,
}

pub fn against_budget_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Compared = read(payload)?;
    let variance = sent.budgeted_cost.minus(&sent.actual_cost);
    let status = if variance.is_zero() {
        "On budget"
    } else if variance.is_negative() {
        "Over budget"
    } else {
        "Under budget"
    };
    Ok(json!({
        "actual_cost": as_sent(&sent.actual_cost),
        "budgeted_cost": as_sent(&sent.budgeted_cost),
        "variance": as_sent(&variance),
        "variance_percent": text_or_null(percent(&variance, &sent.budgeted_cost).as_ref(), 2),
        "status": status,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Parts {
    actual_material: Money,
    budgeted_material: Money,
    actual_labour: Money,
    budgeted_labour: Money,
    actual_overhead: Money,
    budgeted_overhead: Money,
}

pub fn breakdown_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Parts = read(payload)?;
    let mut together = Money::zero();
    let mut line = |actual: &Money, budgeted: &Money| {
        let variance = budgeted.minus(actual);
        together = together.plus(&variance);
        json!({
            "actual": as_sent(actual),
            "budgeted": as_sent(budgeted),
            "variance": as_sent(&variance),
        })
    };
    let material = line(&sent.actual_material, &sent.budgeted_material);
    let labour = line(&sent.actual_labour, &sent.budgeted_labour);
    let overhead = line(&sent.actual_overhead, &sent.budgeted_overhead);
    Ok(json!({
        "material": material,
        "labour": labour,
        "overhead": overhead,
        "total_variance": as_sent(&together),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_much_times_what_it_cost() {
        let material =
            material_from_json(&json!({"actual_quantity": 320, "actual_price_per_unit": "19.005"}));
        assert_eq!(material.unwrap()["actual_material_cost"], json!("6081.60"));
        let labour = labour_from_json(&json!({"actual_hours": 400, "actual_rate_per_hour": 15}));
        assert_eq!(labour.unwrap()["actual_labour_cost"], json!("6000.00"));
        let total = total_from_json(&json!({
            "actual_direct_material": 200, "actual_direct_labour": 450, "actual_overhead": 350
        }));
        assert_eq!(total.unwrap()["total_actual_cost"], json!("1000.00"));
    }

    #[test]
    fn over_under_and_on_the_budget() {
        let ask = |actual: i64, budget: i64| {
            against_budget_from_json(&json!({"actual_cost": actual, "budgeted_cost": budget}))
                .unwrap()
        };
        assert_eq!(ask(900, 1000)["variance_percent"], json!("10.00"));
        assert_eq!(ask(900, 1000)["status"], json!("Under budget"));
        assert_eq!(ask(1100, 1000)["variance"], json!("-100.00"));
        assert_eq!(ask(1100, 1000)["status"], json!("Over budget"));
        assert_eq!(ask(1000, 1000)["status"], json!("On budget"));
        assert_eq!(ask(5, 0)["variance_percent"], Value::Null);
    }

    #[test]
    fn the_parts_come_to_the_whole() {
        let answer = breakdown_from_json(&json!({
            "actual_material": 6120, "budgeted_material": 6000, "actual_labour": 5888, "budgeted_labour": 6000,
            "actual_overhead": 3200, "budgeted_overhead": 4000
        }))
        .unwrap();
        assert_eq!(answer["material"]["variance"], json!("-120.00"));
        assert_eq!(answer["total_variance"], json!("792.00"));
    }
}

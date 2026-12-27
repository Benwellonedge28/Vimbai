//! What something is planned to cost, and what the plan would be for what was really made.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Planned {
    #[serde(default)]
    department: String,
    #[serde(default)]
    period: String,
    direct_material: Money,
    direct_labour: Money,
    overhead: Money,
    #[serde(default)]
    other_costs: Money,
}

pub fn create_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Planned = read(payload)?;
    let total = sent
        .direct_material
        .plus(&sent.direct_labour)
        .plus(&sent.overhead)
        .plus(&sent.other_costs);
    Ok(json!({
        "department": sent.department,
        "period": sent.period,
        "direct_material": as_sent(&sent.direct_material),
        "direct_labour": as_sent(&sent.direct_labour),
        "overhead": as_sent(&sent.overhead),
        "other_costs": as_sent(&sent.other_costs),
        "total_budgeted_cost": as_sent(&total),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Flexible {
    #[serde(alias = "variable_cost_per_unit")]
    budgeted_cost_per_unit: Money,
    #[serde(default)]
    fixed_cost: Money,
    budgeted_output: Money,
    actual_output: Money,
}

/// The plan for what was really made. `fixed_cost` stays the same whatever is made.
///
/// The variance is what the plan grew by, so more output is above zero here and below zero in `compare_output_from_json`.
pub fn flexible_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Flexible = read(payload)?;
    let plan = |units: &Money| {
        sent.budgeted_cost_per_unit
            .times(units)
            .plus(&sent.fixed_cost)
    };
    let (original, flexed) = (plan(&sent.budgeted_output), plan(&sent.actual_output));
    Ok(json!({
        "budgeted_cost_per_unit": as_sent(&sent.budgeted_cost_per_unit),
        "fixed_cost": as_sent(&sent.fixed_cost),
        "budgeted_output": as_sent(&sent.budgeted_output),
        "actual_output": as_sent(&sent.actual_output),
        "original_budget": text(&original, 2),
        "flexed_budget": text(&flexed, 2),
        "volume_variance": text(&flexed.minus(&original), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Item {
    #[serde(default)]
    item: String,
    amount: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct Items {
    budgeted_costs: Vec<Item>,
}

/// The items together. One without an amount is named, and there is no total without it.
pub fn total_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Items = read(payload)?;
    let missing: Vec<&str> = sent
        .budgeted_costs
        .iter()
        .filter(|item| item.amount.is_none())
        .map(|item| item.item.as_str())
        .collect();
    let total = missing.is_empty().then(|| {
        Money::sum(
            sent.budgeted_costs
                .iter()
                .filter_map(|item| item.amount.as_ref()),
        )
    });
    let items: Vec<Value> = sent
        .budgeted_costs
        .iter()
        .map(|item| json!({"item": item.item, "amount": item.amount.as_ref().map(as_sent)}))
        .collect();
    Ok(json!({
        "budget_items": items,
        "total_budgeted_cost": text_or_null(total.as_ref(), 2),
        "missing_figures": missing,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Output {
    budgeted_units: Money,
    actual_units: Money,
    budgeted_cost_per_unit: Money,
}

pub fn compare_output_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Output = read(payload)?;
    let budgeted = sent.budgeted_units.times(&sent.budgeted_cost_per_unit);
    let flexed = sent.actual_units.times(&sent.budgeted_cost_per_unit);
    Ok(json!({
        "budgeted_units": as_sent(&sent.budgeted_units),
        "actual_units": as_sent(&sent.actual_units),
        "budgeted_cost_per_unit": as_sent(&sent.budgeted_cost_per_unit),
        "budgeted_total_cost": text(&budgeted, 2),
        "flexed_budget_cost": text(&flexed, 2),
        "output_variance": text(&budgeted.minus(&flexed), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Shares {
    total_budgeted_cost: Money,
    material_percent: Money,
    labour_percent: Money,
    overhead_percent: Money,
}

/// A total split by percentages. They may miss 100 by a hundredth, and the parts still come to the total.
///
/// Percentages that do not come to 100 are answered with an `error`, as the service did.
pub fn breakdown_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Shares = read(payload)?;
    let shares = [
        sent.material_percent,
        sent.labour_percent,
        sent.overhead_percent,
    ];
    for share in &shares {
        not_below_zero(share, "a percentage")?;
    }
    let hundredth = Money::from_i64(1).over(&Money::from_i64(100));
    if Money::sum(&shares).minus(&Money::from_i64(100)).abs() > hundredth {
        return Ok(json!({ "error": "Percentages must sum to 100" }));
    }
    let parts = sent.total_budgeted_cost.allocate(&shares, 2);
    Ok(json!({
        "total_budgeted_cost": text(&sent.total_budgeted_cost, 2),
        "material": text(&parts[0], 2),
        "labour": text(&parts[1], 2),
        "overhead": text(&parts[2], 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_is_its_parts() {
        let answer = create_from_json(&json!({
            "department": "Assembly", "direct_material": 12000, "direct_labour": 4500, "overhead": "1500.25"
        }))
        .unwrap();
        assert_eq!(answer["total_budgeted_cost"], json!("18000.25"));
        assert_eq!(answer["other_costs"], json!("0.00"));
    }

    #[test]
    fn fixed_costs_do_not_follow_the_output() {
        let ask = |fixed: i64| {
            flexible_from_json(&json!({
                "variable_cost_per_unit": 12, "fixed_cost": fixed, "budgeted_output": 4000, "actual_output": 5000
            }))
            .unwrap()
        };
        assert_eq!(ask(0)["flexed_budget"], json!("60000.00"));
        assert_eq!(ask(40000)["original_budget"], json!("88000.00"));
        assert_eq!(ask(40000)["flexed_budget"], json!("100000.00"));
        assert_eq!(ask(40000)["volume_variance"], json!("12000.00"));
    }

    #[test]
    fn an_item_without_an_amount_gives_no_total() {
        let ask = |last: Value| {
            total_from_json(
                &json!({"budgeted_costs": [{"item": "material", "amount": 12000}, last]}),
            )
            .unwrap()
        };
        let whole = ask(json!({"item": "labour", "amount": "0.5"}));
        assert_eq!(whole["total_budgeted_cost"], json!("12000.50"));
        let part = ask(json!({"item": "overhead"}));
        assert_eq!(part["total_budgeted_cost"], Value::Null);
        assert_eq!(part["missing_figures"], json!(["overhead"]));
    }

    #[test]
    fn less_output_than_planned() {
        let answer = compare_output_from_json(&json!({
            "budgeted_units": 1000, "actual_units": 900, "budgeted_cost_per_unit": 4
        }))
        .unwrap();
        assert_eq!(answer["output_variance"], json!("400.00"));
    }

    #[test]
    fn the_parts_come_to_the_total() {
        let ask = |last: &str| {
            breakdown_from_json(&json!({
                "total_budgeted_cost": 100, "material_percent": "33.33", "labour_percent": "33.33", "overhead_percent": last
            }))
            .unwrap()
        };
        let answer = ask("33.33");
        assert_eq!(answer["material"], json!("33.34"));
        assert_eq!(answer["labour"], json!("33.33"));
        assert_eq!(answer["overhead"], json!("33.33"));
        assert_eq!(ask("33.36")["error"], json!("Percentages must sum to 100"));
    }
}

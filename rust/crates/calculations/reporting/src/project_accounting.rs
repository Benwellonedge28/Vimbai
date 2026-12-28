//! What a project costs, how much of its budget is left, and the work that was done and not yet billed.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{percent, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Cost {
    amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct CostsRequest {
    #[serde(default)]
    project_id: Value,
    #[serde(default)]
    costs: Vec<Cost>,
    /// The hours of each person or group.
    #[serde(default)]
    labor_hours: BTreeMap<String, Money>,
    /// What an hour of work costs.
    #[serde(default)]
    labor_rate: Option<Money>,
    /// The hours the same people could have worked.
    #[serde(default)]
    available_hours: Option<Money>,
    #[serde(default)]
    billable_amounts: BTreeMap<String, Money>,
}

/// What a project costs and earns.
///
/// - `materials` is every cost line that was sent, whatever it was for;
/// - work costs its hours times `labor_rate`. With hours and no rate, the cost of the work and all that follows from it is
///   null;
/// - the margin is the profit as a part of what is billed.
///
/// Until 2026-12-26 every hour cost 75, the margin left the work out while the profit did not, and every project used 85.5%
/// of its hours.
pub fn costs_from_json(payload: &Value) -> Result<Value, String> {
    let request: CostsRequest = read(payload)?;
    let materials = Money::sum(request.costs.iter().map(|cost| &cost.amount));
    let hours = Money::sum(request.labor_hours.values());
    let billable = Money::sum(request.billable_amounts.values());
    let labor = match &request.labor_rate {
        _ if hours.is_zero() => Some(Money::zero()),
        rate => rate.as_ref().map(|rate| hours.times(rate)),
    };
    let total = labor.as_ref().map(|labor| materials.plus(labor));
    let profit = total.as_ref().map(|total| billable.minus(total));
    let margin = profit
        .as_ref()
        .and_then(|profit| percent(profit, &billable));
    let used = request
        .available_hours
        .as_ref()
        .and_then(|all| percent(&hours, all));
    Ok(json!({
        "project_id": request.project_id,
        "total_cost": text_or_null(total.as_ref(), 2),
        "total_billable": text(&billable, 2),
        "profit": text_or_null(profit.as_ref(), 2),
        "margin": text_or_null(margin.as_ref(), 2),
        "cost_breakdown": {
            "materials": text(&materials, 2),
            "labor": text_or_null(labor.as_ref(), 2),
        },
        "utilization_rate": text_or_null(used.as_ref(), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct BudgetItem {
    #[serde(default)]
    name: String,
    amount: Money,
    #[serde(default)]
    spent: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct BudgetRequest {
    #[serde(default)]
    project_id: Value,
    #[serde(default)]
    budget_items: Vec<BudgetItem>,
    #[serde(default)]
    contingencies: Money,
}

/// The budget of a project. What remains is the whole budget less what was spent, and is known only when `spent` was sent for
/// every item. An item that went over its amount is in `variance_alerts`.
///
/// Until 2026-12-26 what remained was always the contingency, and there never was an alert.
pub fn budget_from_json(payload: &Value) -> Result<Value, String> {
    let request: BudgetRequest = read(payload)?;
    let items = &request.budget_items;
    let allocated = Money::sum(items.iter().map(|item| &item.amount));
    let total = allocated.plus(&request.contingencies);
    let spent = items
        .iter()
        .try_fold(Money::zero(), |sum, item| {
            Some(sum.plus(item.spent.as_ref()?))
        })
        .filter(|_| !items.is_empty());
    let alerts: Vec<Value> = items
        .iter()
        .filter_map(|item| {
            let over = item.spent.as_ref()?.minus(&item.amount);
            (over > Money::zero()).then(|| json!({ "item": item.name, "over_by": text(&over, 2) }))
        })
        .collect();
    Ok(json!({
        "project_id": request.project_id,
        "total_budget": text(&total, 2),
        "allocated": text(&allocated, 2),
        "contingency": text(&request.contingencies, 2),
        "spent": text_or_null(spent.as_ref(), 2),
        "remaining": text_or_null(spent.map(|spent| total.minus(&spent)).as_ref(), 2),
        "variance_alerts": alerts,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct ProgressRequest {
    #[serde(default)]
    project_id: Value,
    costs_incurred: Money,
    recognized_revenue: Money,
    total_revenue: Money,
    /// What is added to the costs when they are billed, in hundredths.
    #[serde(default)]
    markup: Option<Money>,
}

/// Work that was done and not yet billed. `billable_wip` is its cost with `markup` added, and null when that was not sent.
///
/// Until 2026-12-26 it was 30% for every project.
pub fn progress_from_json(payload: &Value) -> Result<Value, String> {
    let request: ProgressRequest = read(payload)?;
    let costs = &request.costs_incurred;
    let hundred = Money::from_i64(100);
    let billed = request
        .markup
        .map(|markup| costs.times(&hundred.plus(&markup)).over(&hundred));
    Ok(json!({
        "project_id": request.project_id,
        "wip_value": text(costs, 2),
        "billable_wip": text_or_null(billed.as_ref(), 2),
        "recognized_to_date": text(&request.recognized_revenue, 2),
        "pending_revenue": text(&request.total_revenue.minus(&request.recognized_revenue), 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Value {
        json!({
            "project_id": "p-1", "costs": [{ "amount": 500 }], "labor_hours": { "eng": 2, "ops": "0.5" },
            "labor_rate": 60, "available_hours": 4, "billable_amounts": { "a": 1000 },
        })
    }

    #[test]
    fn the_margin_and_the_profit_agree() {
        let out = costs_from_json(&project()).unwrap();
        assert_eq!(
            out["cost_breakdown"],
            json!({ "materials": "500.00", "labor": "150.00" })
        );
        assert_eq!(out["total_cost"], "650.00");
        assert_eq!(out["profit"], "350.00");
        assert_eq!(out["margin"], "35.00");
        assert_eq!(out["utilization_rate"], "62.50");
    }

    #[test]
    fn work_without_a_rate_has_no_cost() {
        let mut asked = project();
        asked["labor_rate"] = Value::Null;
        asked["available_hours"] = Value::Null;
        let out = costs_from_json(&asked).unwrap();
        for figure in ["total_cost", "profit", "margin", "utilization_rate"] {
            assert!(out[figure].is_null(), "{figure}");
        }
        // without any work the rate is not needed
        let idle =
            costs_from_json(&json!({ "project_id": "p-1", "costs": [{ "amount": 3 }] })).unwrap();
        assert_eq!(idle["profit"], "-3.00");
        assert!(idle["margin"].is_null());
    }

    #[test]
    fn what_remains_of_a_budget_is_what_was_not_spent() {
        let mut asked = json!({
            "project_id": "p-1", "contingencies": 500,
            "budget_items": [{ "name": "steel", "amount": 2000, "spent": 2100 }, { "name": "paint", "amount": 300 }],
        });
        let out = budget_from_json(&asked).unwrap();
        assert_eq!(out["total_budget"], "2800.00");
        assert!(out["remaining"].is_null());
        assert_eq!(
            out["variance_alerts"],
            json!([{ "item": "steel", "over_by": "100.00" }])
        );
        asked["budget_items"][1]["spent"] = json!(100);
        assert_eq!(budget_from_json(&asked).unwrap()["remaining"], "600.00");
    }

    #[test]
    fn work_in_progress_is_billed_with_its_own_markup() {
        let mut asked = json!({
            "project_id": "p-1", "costs_incurred": 4000, "recognized_revenue": 5000, "total_revenue": 9000,
        });
        let out = progress_from_json(&asked).unwrap();
        assert!(out["billable_wip"].is_null());
        assert_eq!(out["pending_revenue"], "4000.00");
        asked["markup"] = json!(30);
        assert_eq!(
            progress_from_json(&asked).unwrap()["billable_wip"],
            "5200.00"
        );
        asked["costs_incurred"] = json!("many");
        assert!(progress_from_json(&asked).is_err());
    }
}

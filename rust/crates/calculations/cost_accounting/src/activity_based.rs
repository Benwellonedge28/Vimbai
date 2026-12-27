//! Sharing overhead by what causes it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{as_sent, not_below_zero, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Activity {
    activity_id: String,
    #[serde(default)]
    activity_name: String,
    /// `unit_level`, `batch_level` or `product_level`.
    activity_type: String,
    cost_pool: Money,
    #[serde(default)]
    cost_driver: String,
    #[serde(default)]
    driver_volume: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Product {
    product_id: String,
    #[serde(default)]
    product_name: String,
    units_produced: Option<Money>,
    #[serde(default)]
    unit_level_drivers: BTreeMap<String, Money>,
    #[serde(default)]
    batch_level_drivers: BTreeMap<String, Money>,
    /// Amounts, not numbers of times.
    #[serde(default)]
    product_level_activities: BTreeMap<String, Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    activities: Vec<Activity>,
    products: Vec<Product>,
}

/// What each time costs, and what each product takes of it.
///
/// `unit_costs` needs `units_produced`. Until 2026-12-27 it was the number of times the activities were used, added
/// together, which is no cost. What no product took is in `not_allocated`, and a driver without an activity of its kind is
/// named in `unknown_activities`.
pub fn calculate_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let mut rates: BTreeMap<(&str, &str), Option<Money>> = BTreeMap::new();
    let mut rows = Vec::with_capacity(request.activities.len());
    for activity in &request.activities {
        not_below_zero(&activity.driver_volume, "driver_volume")
            .map_err(|why| format!("{}: {why}", activity.activity_id))?;
        let rate = ratio(&activity.cost_pool, &activity.driver_volume);
        rows.push(json!({
            "activity_id": activity.activity_id,
            "activity_name": activity.activity_name,
            "activity_type": activity.activity_type,
            "cost_driver": activity.cost_driver,
            "rate_per_driver": text_or_null(rate.as_ref(), 4),
        }));
        rates.insert((&activity.activity_type, &activity.activity_id), rate);
    }

    let mut unknown = BTreeSet::new();
    let mut together = Money::zero();
    let mut costs = Vec::with_capacity(request.products.len());
    let mut unit_costs = Map::new();
    let mut missing = Vec::new();
    for product in &request.products {
        let mut level = |kind: &str, drivers: &BTreeMap<String, Money>| -> Result<Money, String> {
            let mut cost = Money::zero();
            for (activity, times) in drivers {
                match rates.get(&(kind, activity.as_str())) {
                    Some(Some(rate)) => cost = cost.plus(&rate.times(times)),
                    Some(None) if times.is_zero() => {}
                    Some(None) => {
                        return Err(format!(
                            "{activity}: driver_volume has to be above zero, {} uses it",
                            product.product_id
                        ))
                    }
                    None => {
                        unknown.insert(activity.clone());
                    }
                }
            }
            Ok(cost)
        };
        let unit = level("unit_level", &product.unit_level_drivers)?;
        let batch = level("batch_level", &product.batch_level_drivers)?;
        let own = Money::sum(product.product_level_activities.values());
        let total = Money::sum([&unit, &batch, &own]);
        together = together.plus(&total);
        costs.push(json!({
            "product_id": product.product_id,
            "product_name": product.product_name,
            "unit_level_cost": text(&unit, 2),
            "batch_level_cost": text(&batch, 2),
            "product_level_cost": text(&own, 2),
            "total_product_cost": text(&total, 2),
        }));
        let each = product
            .units_produced
            .as_ref()
            .and_then(|units| ratio(&total, units));
        if product.units_produced.is_none() {
            missing.push(format!("units_produced of {}", product.product_id));
        }
        unit_costs.insert(product.product_id.clone(), text_or_null(each.as_ref(), 4));
    }
    let pools = Money::sum(
        request
            .activities
            .iter()
            .map(|activity| &activity.cost_pool),
    );
    Ok(json!({
        "company_id": request.company_id,
        "activity_rates": rows,
        "product_costs": costs,
        "unit_costs": unit_costs,
        "total_cost_pools": as_sent(&pools),
        "total_overhead_allocated": text(&together, 2),
        "not_allocated": text(&pools.minus(&together), 2),
        "unknown_activities": unknown,
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(machining: i64, units: Value) -> Result<Value, String> {
        calculate_from_json(&json!({
            "activities": [
                {"activity_id": "machining", "activity_type": "unit_level", "cost_pool": 10000, "driver_volume": machining},
                {"activity_id": "setup", "activity_type": "batch_level", "cost_pool": 5000, "driver_volume": 50},
                {"activity_id": "design", "activity_type": "product_level", "cost_pool": 2000}
            ],
            "products": [{
                "product_id": "p", "units_produced": units, "unit_level_drivers": {"machining": 100, "polishing": 7},
                "batch_level_drivers": {"setup": 5}, "product_level_activities": {"design": 500}
            }]
        }))
    }

    #[test]
    fn a_product_takes_what_it_causes() {
        let answer = ask(1000, json!(400)).unwrap();
        assert_eq!(
            answer["activity_rates"][0]["rate_per_driver"],
            json!("10.0000")
        );
        assert_eq!(answer["activity_rates"][2]["rate_per_driver"], Value::Null);
        let product = &answer["product_costs"][0];
        assert_eq!(product["unit_level_cost"], json!("1000.00"));
        assert_eq!(product["batch_level_cost"], json!("500.00"));
        assert_eq!(product["total_product_cost"], json!("2000.00"));
        assert_eq!(answer["total_overhead_allocated"], json!("2000.00"));
        assert_eq!(answer["not_allocated"], json!("15000.00"));
        assert_eq!(answer["unknown_activities"], json!(["polishing"]));
    }

    #[test]
    fn the_cost_of_one_is_money_and_needs_the_units() {
        assert_eq!(
            ask(1000, json!(400)).unwrap()["unit_costs"]["p"],
            json!("5.0000")
        );
        let without = ask(1000, Value::Null).unwrap();
        assert_eq!(without["unit_costs"]["p"], Value::Null);
        assert_eq!(without["missing_figures"], json!(["units_produced of p"]));
    }

    #[test]
    fn an_activity_that_is_used_needs_to_know_how_often_in_all() {
        assert!(ask(0, json!(400)).unwrap_err().contains("machining"));
    }
}

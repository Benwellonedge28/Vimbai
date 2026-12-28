//! Whether to take a special order at a lower price.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, not_below_zero, percent, read, text, text_or_null,
};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct OrderRequest {
    #[serde(default)]
    order_id: String,
    #[serde(default)]
    product_id: String,
    #[serde(default)]
    product_name: String,
    #[serde(default)]
    customer_name: String,
    normal_selling_price: Money,
    offered_price: Money,
    variable_cost_per_unit: Money,
    units_requested: Money,
    full_cost_per_unit: Option<Money>,
    #[serde(default)]
    incremental_fixed_costs: Money,
    #[serde(default)]
    displaced_sales_units: Money,
    #[serde(default)]
    displaced_contribution_per_unit: Money,
}

/// An order is worth what it brings above its variable cost, less the fixed costs it adds and less what is lost on the
/// sales it takes the place of.
///
/// The lowest price that can be accepted covers all of these. Until 2026-12-27 the added fixed costs were in that price and
/// not in the advice, so an order that lost money was accepted.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let order: OrderRequest = read(payload)?;
    let units = &order.units_requested;
    above_zero(units, "units_requested")?;
    not_below_zero(&order.incremental_fixed_costs, "incremental_fixed_costs")?;
    not_below_zero(&order.displaced_sales_units, "displaced_sales_units")?;

    let below = order.normal_selling_price.minus(&order.offered_price);
    let each = order.offered_price.minus(&order.variable_cost_per_unit);
    let contribution = each.times(units);
    let lost = order
        .displaced_sales_units
        .times(&order.displaced_contribution_per_unit);
    let added = order.incremental_fixed_costs.plus(&lost);
    let net = contribution.minus(&added);

    let (recommendation, conditions) = if net.is_negative() {
        (
            "REJECT",
            vec![
                format!("The order loses {}", net.abs().to_fixed(2)),
                "Would reduce overall profitability".to_string(),
            ],
        )
    } else if net.is_zero() {
        (
            "INDIFFERENT",
            vec!["Consider strategic value of customer relationship".to_string()],
        )
    } else if lost.is_zero() {
        (
            "ACCEPT",
            vec![format!("The order adds {}", net.to_fixed(2))],
        )
    } else {
        (
            "ACCEPT_WITH_CONDITIONS",
            vec![
                format!("The order adds {}", net.to_fixed(2)),
                "Consider impact on existing customers".to_string(),
            ],
        )
    };
    Ok(json!({
        "order_id": order.order_id,
        "product_id": order.product_id,
        "product_name": order.product_name,
        "customer_name": order.customer_name,
        "normal_selling_price": as_sent(&order.normal_selling_price),
        "offered_price": as_sent(&order.offered_price),
        "variable_cost_per_unit": as_sent(&order.variable_cost_per_unit),
        "units_requested": as_sent(units),
        "total_fixed_cost_incremental": as_sent(&order.incremental_fixed_costs),
        "price_below_normal": text(&below, 2),
        "price_below_normal_percentage": text_or_null(percent(&below, &order.normal_selling_price).as_ref(), 2),
        "contribution_per_unit_at_normal": text(&order.normal_selling_price.minus(&order.variable_cost_per_unit), 2),
        "contribution_per_unit_at_offered": text(&each, 2),
        "contribution_from_order": text(&contribution, 2),
        "total_relevant_cost": text(&order.variable_cost_per_unit.times(units).plus(&added), 2),
        "minimum_acceptable_price": text(&order.variable_cost_per_unit.plus(&added.over(units)), 4),
        "opportunity_cost": text(&lost, 2),
        "net_contribution": text(&net, 2),
        "full_cost_per_unit": order.full_cost_per_unit.as_ref().map(as_sent),
        "recommendation": recommendation,
        "conditions": conditions,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct OneTimeOrder {
    #[serde(default)]
    product_name: String,
    offered_price: Money,
    variable_cost_per_unit: Money,
    units: Money,
    #[serde(deserialize_with = "yes_or_no")]
    has_spare_capacity: bool,
}

/// In an address everything is text, so `true` and `"true"` are the same.
pub(crate) fn yes_or_no<'de, D: serde::Deserializer<'de>>(from: D) -> Result<bool, D::Error> {
    match Value::deserialize(from)? {
        Value::Bool(answer) => Ok(answer),
        Value::String(answer) if answer == "true" => Ok(true),
        Value::String(answer) if answer == "false" => Ok(false),
        other => Err(serde::de::Error::custom(format!(
            "{other} is neither true nor false"
        ))),
    }
}

/// One order without added fixed costs. Whether there is room for it has to be sent.
pub fn one_time_from_json(payload: &Value) -> Result<Value, String> {
    let order: OneTimeOrder = read(payload)?;
    above_zero(&order.units, "units")?;
    let each = order.offered_price.minus(&order.variable_cost_per_unit);
    let total = each.times(&order.units);
    let (recommendation, reason) = if each.is_negative() {
        ("REJECT", "Price below variable cost".to_string())
    } else if each.is_zero() {
        (
            "INDIFFERENT",
            "Price only covers the variable cost".to_string(),
        )
    } else if order.has_spare_capacity {
        (
            "ACCEPT",
            format!(
                "Spare capacity available. Generates {} contribution.",
                total.to_fixed(2)
            ),
        )
    } else {
        (
            "CONSIDER",
            "No spare capacity - would need to reduce regular production".to_string(),
        )
    };
    Ok(json!({
        "product_name": order.product_name,
        "offered_price": as_sent(&order.offered_price),
        "variable_cost_per_unit": as_sent(&order.variable_cost_per_unit),
        "units": as_sent(&order.units),
        "contribution_per_unit": text(&each, 2),
        "total_contribution": text(&total, 2),
        "minimum_acceptable_price": as_sent(&order.variable_cost_per_unit),
        "has_spare_capacity": order.has_spare_capacity,
        "recommendation": recommendation,
        "reason": reason,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(price: i64, fixed: i64, displaced: i64) -> Value {
        analyse_from_json(&json!({
            "normal_selling_price": 15, "offered_price": price, "variable_cost_per_unit": 10, "units_requested": 100,
            "incremental_fixed_costs": fixed, "displaced_sales_units": displaced, "displaced_contribution_per_unit": 5
        }))
        .unwrap()
    }

    #[test]
    fn an_order_pays_for_the_fixed_costs_it_adds() {
        let answer = order(12, 2000, 0);
        assert_eq!(answer["net_contribution"], json!("-1800.00"));
        assert_eq!(answer["minimum_acceptable_price"], json!("30.0000"));
        assert_eq!(answer["recommendation"], json!("REJECT"));
        assert_eq!(order(12, 50, 0)["recommendation"], json!("ACCEPT"));
        assert_eq!(order(12, 50, 0)["net_contribution"], json!("150.00"));
    }

    #[test]
    fn the_sales_it_takes_the_place_of_count_as_well() {
        let answer = order(12, 0, 20);
        assert_eq!(answer["opportunity_cost"], json!("100.00"));
        assert_eq!(answer["net_contribution"], json!("100.00"));
        assert_eq!(answer["minimum_acceptable_price"], json!("11.0000"));
        assert_eq!(answer["recommendation"], json!("ACCEPT_WITH_CONDITIONS"));
        assert_eq!(order(12, 100, 20)["recommendation"], json!("INDIFFERENT"));
        assert_eq!(order(12, 101, 20)["recommendation"], json!("REJECT"));
    }

    #[test]
    fn the_lowest_price_is_the_one_that_changes_nothing() {
        let answer = order(11, 0, 20);
        assert_eq!(answer["net_contribution"], json!("0.00"));
        assert_eq!(answer["recommendation"], json!("INDIFFERENT"));
    }

    #[test]
    fn an_order_of_nothing_is_refused() {
        assert!(analyse_from_json(&json!({
            "normal_selling_price": 15, "offered_price": 12, "variable_cost_per_unit": 10, "units_requested": 0
        }))
        .is_err());
    }

    #[test]
    fn a_one_time_order_needs_to_know_whether_there_is_room() {
        let ask = |price: i64, room: Value| {
            one_time_from_json(&json!({
                "offered_price": price, "variable_cost_per_unit": 120, "units": 2000, "has_spare_capacity": room
            }))
        };
        let answer = |price, room| ask(price, room).unwrap()["recommendation"].clone();
        assert_eq!(answer(140, json!(true)), json!("ACCEPT"));
        assert_eq!(answer(140, json!("false")), json!("CONSIDER"));
        assert_eq!(answer(120, json!(true)), json!("INDIFFERENT"));
        assert_eq!(answer(100, json!(true)), json!("REJECT"));
        assert!(ask(140, Value::Null).is_err());
    }
}

//! What each sale brings in above its own cost, and what is left after the fixed costs.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, percent, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Item {
    cost_name: String,
    cost_code: String,
    variable_cost: Money,
    fixed_cost: Money,
    units: Money,
    cost_driver: String,
}

pub fn cost_item_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Item = read(payload)?;
    Ok(json!({
        "cost_name": sent.cost_name,
        "cost_code": sent.cost_code,
        "variable_cost": as_sent(&sent.variable_cost),
        "fixed_cost": as_sent(&sent.fixed_cost),
        "total_cost": as_sent(&sent.variable_cost.plus(&sent.fixed_cost)),
        "unit_variable_cost": text_or_null(ratio(&sent.variable_cost, &sent.units).as_ref(), 4),
        "units": as_sent(&sent.units),
        "cost_driver": sent.cost_driver,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Statement {
    company_id: String,
    period: String,
    sales_revenue: Money,
    variable_costs: BTreeMap<String, Money>,
    fixed_costs: Money,
}

pub fn income_statement_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Statement = read(payload)?;
    let variable = Money::sum(sent.variable_costs.values());
    let contribution = sent.sales_revenue.minus(&variable);
    let breakdown: BTreeMap<&String, Value> = sent
        .variable_costs
        .iter()
        .map(|(name, cost)| (name, as_sent(cost)))
        .collect();
    Ok(json!({
        "company_id": sent.company_id,
        "period": sent.period,
        "sales_revenue": as_sent(&sent.sales_revenue),
        "total_variable_costs": as_sent(&variable),
        "contribution": as_sent(&contribution),
        "fixed_costs": as_sent(&sent.fixed_costs),
        "profit": as_sent(&contribution.minus(&sent.fixed_costs)),
        "variable_cost_breakdown": breakdown,
    }))
}

/// What one sale brings in, its part of the price in hundredths, and what all of them bring in.
fn contribution(price: &Money, cost: &Money, units: &Money) -> (Money, Value, Money) {
    let each = price.minus(cost);
    let part = text_or_null(percent(&each, price).as_ref(), 2);
    let together = each.times(units);
    (each, part, together)
}

#[derive(Debug, Clone, Deserialize)]
struct Product {
    product_id: String,
    selling_price: Money,
    variable_cost_per_unit: Money,
    units_sold: Money,
    #[serde(default)]
    fixed_costs: Money,
}

pub fn contribution_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Product = read(payload)?;
    let (each, part, together) = contribution(
        &sent.selling_price,
        &sent.variable_cost_per_unit,
        &sent.units_sold,
    );
    Ok(json!({
        "product_id": sent.product_id,
        "selling_price": as_sent(&sent.selling_price),
        "variable_cost_per_unit": as_sent(&sent.variable_cost_per_unit),
        "contribution_per_unit": as_sent(&each),
        "contribution_margin_ratio": part,
        "total_contribution": text(&together, 2),
        "fixed_costs_allocated": as_sent(&sent.fixed_costs),
        "profit_from_product": text(&together.minus(&sent.fixed_costs), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Forecast {
    selling_price: Money,
    variable_cost_per_unit: Money,
    fixed_costs: Money,
    expected_units: Money,
}

pub fn forecast_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Forecast = read(payload)?;
    let (each, part, together) = contribution(
        &sent.selling_price,
        &sent.variable_cost_per_unit,
        &sent.expected_units,
    );
    Ok(json!({
        "selling_price": as_sent(&sent.selling_price),
        "variable_cost_per_unit": as_sent(&sent.variable_cost_per_unit),
        "contribution_per_unit": as_sent(&each),
        "contribution_margin_ratio": part,
        "expected_units": as_sent(&sent.expected_units),
        "total_contribution": text(&together, 2),
        "fixed_costs": as_sent(&sent.fixed_costs),
        "forecast_profit": text(&together.minus(&sent.fixed_costs), 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cost_with_a_fixed_and_a_variable_part() {
        let ask = |units: i64| {
            cost_item_from_json(&json!({
                "cost_name": "Power", "cost_code": "E-1", "variable_cost": 30, "fixed_cost": 10, "units": units, "cost_driver": "hours"
            }))
            .unwrap()
        };
        assert_eq!(ask(3)["total_cost"], json!("40.00"));
        assert_eq!(ask(3)["unit_variable_cost"], json!("10.0000"));
        assert_eq!(ask(0)["unit_variable_cost"], Value::Null);
    }

    #[test]
    fn a_statement_with_the_variable_costs_first() {
        let answer = income_statement_from_json(&json!({
            "company_id": "c", "period": "2026", "sales_revenue": "100000000000000000000.10",
            "variable_costs": {"materials": "0.03", "labour": "0.04"}, "fixed_costs": "0.01"
        }))
        .unwrap();
        assert_eq!(answer["contribution"], json!("100000000000000000000.03"));
        assert_eq!(answer["profit"], json!("100000000000000000000.02"));
        assert_eq!(answer["variable_cost_breakdown"]["labour"], json!("0.04"));
    }

    #[test]
    fn what_a_product_brings_in() {
        let ask = |price: i64| {
            contribution_from_json(&json!({
                "product_id": "p", "selling_price": price, "variable_cost_per_unit": 6, "units_sold": 5, "fixed_costs": 8
            }))
            .unwrap()
        };
        assert_eq!(ask(10)["contribution_margin_ratio"], json!("40.00"));
        assert_eq!(ask(10)["total_contribution"], json!("20.00"));
        assert_eq!(ask(10)["profit_from_product"], json!("12.00"));
        assert_eq!(ask(0)["contribution_margin_ratio"], Value::Null);
    }

    #[test]
    fn a_forecast_takes_the_fixed_costs_off_once() {
        let answer = forecast_from_json(&json!({
            "selling_price": 250, "variable_cost_per_unit": 150, "fixed_costs": 40000, "expected_units": 800
        }))
        .unwrap();
        assert_eq!(answer["forecast_profit"], json!("40000.00"));
    }
}

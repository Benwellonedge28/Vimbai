//! How far sales can fall before there is a loss.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, not_below_zero, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

/// From 20 hundredths the risk is low, from 10 it is medium.
fn risk(percentage: &Money) -> &'static str {
    if *percentage >= Money::from_i64(20) {
        "low"
    } else if *percentage >= Money::from_i64(10) {
        "medium"
    } else {
        "high"
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Known {
    current_output: Money,
    current_revenue: Money,
    break_even_output: Money,
    break_even_revenue: Money,
}

/// The margin when the point without a loss is known. Without sales there is none, and no risk is named.
pub fn margin_from_json(payload: &Value) -> Result<Value, String> {
    let known: Known = read(payload)?;
    let units = known.current_output.minus(&known.break_even_output);
    let revenue = known.current_revenue.minus(&known.break_even_revenue);
    let percentage = percent(&revenue, &known.current_revenue);
    Ok(json!({
        "current_output": as_sent(&known.current_output),
        "current_revenue": as_sent(&known.current_revenue),
        "break_even_output": as_sent(&known.break_even_output),
        "break_even_revenue": as_sent(&known.break_even_revenue),
        "margin_of_safety_units": as_sent(&units),
        "margin_of_safety_revenue": text(&revenue, 2),
        "margin_of_safety_percentage": text_or_null(percentage.as_ref(), 2),
        "margin_of_safety_ratio": text_or_null(ratio(&units, &known.current_output).as_ref(), 4),
        "risk_level": percentage.as_ref().map(risk),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Basics {
    selling_price: Money,
    fixed_costs: Money,
    variable_cost_per_unit: Money,
    expected_sales_units: Money,
}

/// The margin from the price and the costs.
///
/// What is sold for no more than it costs never gets there, however much is sold: there is no such point, and the risk is
/// high. Until 2026-12-27 the point was at nothing, and the risk was low.
pub fn margin_from_data_from_json(payload: &Value) -> Result<Value, String> {
    let basics: Basics = read(payload)?;
    above_zero(&basics.selling_price, "selling_price")?;
    not_below_zero(&basics.fixed_costs, "fixed_costs")?;
    not_below_zero(&basics.expected_sales_units, "expected_sales_units")?;
    let each = basics.selling_price.minus(&basics.variable_cost_per_unit);
    let current = basics.expected_sales_units.times(&basics.selling_price);
    let even = (each > Money::zero()).then(|| basics.fixed_costs.over(&each));
    let units = even
        .as_ref()
        .map(|even| basics.expected_sales_units.minus(even));
    let in_money = |units: &Money| units.times(&basics.selling_price);
    let percentage = units
        .as_ref()
        .and_then(|units| percent(units, &basics.expected_sales_units));
    let risk_level = match (&even, &percentage) {
        (None, _) => Some("high"),
        (_, percentage) => percentage.as_ref().map(risk),
    };
    Ok(json!({
        "current_sales_units": as_sent(&basics.expected_sales_units),
        "current_revenue": text(&current, 2),
        "contribution_per_unit": as_sent(&each),
        "break_even_units": text_or_null(even.as_ref(), 4),
        "break_even_revenue": text_or_null(even.as_ref().map(in_money).as_ref(), 2),
        "margin_of_safety_units": text_or_null(units.as_ref(), 4),
        "margin_of_safety_revenue": text_or_null(units.as_ref().map(in_money).as_ref(), 2),
        "margin_of_safety_percentage": text_or_null(percentage.as_ref(), 2),
        "risk_level": risk_level,
        "note": even.is_none().then_some("each unit brings in no more than it costs, so no amount of sales covers the fixed costs"),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Target {
    break_even_revenue: Money,
    target_mos_percentage: Money,
}

/// The sales needed to be so many hundredths above the point without a loss. A margin of all the sales is not possible.
pub fn sales_for_target_from_json(payload: &Value) -> Result<Value, String> {
    let target: Target = read(payload)?;
    not_below_zero(&target.break_even_revenue, "break_even_revenue")?;
    let left = Money::from_i64(100).minus(&target.target_mos_percentage);
    above_zero(&left, "what target_mos_percentage leaves of 100")?;
    let needed = target
        .break_even_revenue
        .times(&Money::from_i64(100))
        .over(&left);
    Ok(json!({
        "break_even_revenue": as_sent(&target.break_even_revenue),
        "target_mos_percentage": as_sent(&target.target_mos_percentage),
        "required_revenue": text(&needed, 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_far_sales_can_fall() {
        let ask = |even: i64| {
            margin_from_json(&json!({
                "current_output": 100, "current_revenue": 1000, "break_even_output": even, "break_even_revenue": even * 10
            }))
            .unwrap()
        };
        let answer = ask(80);
        assert_eq!(answer["margin_of_safety_units"], json!("20.00"));
        assert_eq!(answer["margin_of_safety_percentage"], json!("20.00"));
        assert_eq!(answer["margin_of_safety_ratio"], json!("0.2000"));
        assert_eq!(answer["risk_level"], json!("low"));
        assert_eq!(ask(90)["risk_level"], json!("medium"));
        assert_eq!(ask(91)["risk_level"], json!("high"));
    }

    #[test]
    fn without_sales_there_is_no_margin() {
        let answer = margin_from_json(&json!({
            "current_output": 0, "current_revenue": 0, "break_even_output": 1, "break_even_revenue": 10
        }))
        .unwrap();
        assert_eq!(answer["margin_of_safety_percentage"], Value::Null);
        assert_eq!(answer["risk_level"], Value::Null);
    }

    fn from(price: i64, cost: i64) -> Value {
        margin_from_data_from_json(&json!({
            "selling_price": price, "fixed_costs": 1000, "variable_cost_per_unit": cost, "expected_sales_units": 400
        }))
        .unwrap()
    }

    #[test]
    fn the_point_without_a_loss_from_price_and_costs() {
        let answer = from(10, 6);
        assert_eq!(answer["break_even_units"], json!("250.0000"));
        assert_eq!(answer["break_even_revenue"], json!("2500.00"));
        assert_eq!(answer["margin_of_safety_revenue"], json!("1500.00"));
        assert_eq!(answer["margin_of_safety_percentage"], json!("37.50"));
        assert_eq!(answer["risk_level"], json!("low"));
        assert_eq!(answer["note"], Value::Null);
    }

    #[test]
    fn what_is_sold_below_its_cost_is_a_high_risk() {
        for cost in [10, 12] {
            let answer = from(10, cost);
            assert_eq!(answer["break_even_units"], Value::Null);
            assert_eq!(answer["margin_of_safety_percentage"], Value::Null);
            assert_eq!(answer["risk_level"], json!("high"));
            assert!(answer["note"].is_string());
        }
    }

    #[test]
    fn the_sales_for_a_margin() {
        let ask = |target: i64| {
            sales_for_target_from_json(
                &json!({"break_even_revenue": 800, "target_mos_percentage": target}),
            )
        };
        assert_eq!(ask(20).unwrap()["required_revenue"], json!("1000.00"));
        assert!(ask(100).is_err());
    }
}

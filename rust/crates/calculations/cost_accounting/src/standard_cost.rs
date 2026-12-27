//! What something should cost.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{above_zero, as_sent, read, text};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Material {
    standard_price_per_unit: Money,
    standard_quantity: Money,
}

pub fn material_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Material = read(payload)?;
    Ok(json!({
        "standard_price_per_unit": as_sent(&sent.standard_price_per_unit),
        "standard_quantity": as_sent(&sent.standard_quantity),
        "standard_material_cost": text(&sent.standard_price_per_unit.times(&sent.standard_quantity), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Labour {
    standard_rate_per_hour: Money,
    standard_hours: Money,
}

pub fn labour_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Labour = read(payload)?;
    Ok(json!({
        "standard_rate_per_hour": as_sent(&sent.standard_rate_per_hour),
        "standard_hours": as_sent(&sent.standard_hours),
        "standard_labour_cost": text(&sent.standard_rate_per_hour.times(&sent.standard_hours), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Overhead {
    overhead_rate: Money,
    standard_activity_level: Money,
}

pub fn overhead_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Overhead = read(payload)?;
    Ok(json!({
        "overhead_rate": as_sent(&sent.overhead_rate),
        "standard_activity_level": as_sent(&sent.standard_activity_level),
        "standard_overhead_cost": text(&sent.overhead_rate.times(&sent.standard_activity_level), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Total {
    standard_direct_material: Money,
    standard_direct_labour: Money,
    standard_overhead: Money,
}

pub fn total_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Total = read(payload)?;
    let total = sent
        .standard_direct_material
        .plus(&sent.standard_direct_labour)
        .plus(&sent.standard_overhead);
    Ok(json!({
        "standard_direct_material": as_sent(&sent.standard_direct_material),
        "standard_direct_labour": as_sent(&sent.standard_direct_labour),
        "standard_overhead": as_sent(&sent.standard_overhead),
        "total_standard_cost": as_sent(&total),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct PerUnit {
    standard_material_cost: Money,
    standard_labour_cost: Money,
    standard_overhead: Money,
    units_produced: Money,
}

pub fn per_unit_from_json(payload: &Value) -> Result<Value, String> {
    let sent: PerUnit = read(payload)?;
    above_zero(&sent.units_produced, "units_produced")?;
    let total = sent
        .standard_material_cost
        .plus(&sent.standard_labour_cost)
        .plus(&sent.standard_overhead);
    Ok(json!({
        "standard_material_cost": as_sent(&sent.standard_material_cost),
        "standard_labour_cost": as_sent(&sent.standard_labour_cost),
        "standard_overhead": as_sent(&sent.standard_overhead),
        "total_standard_cost": as_sent(&total),
        "units_produced": as_sent(&sent.units_produced),
        "standard_cost_per_unit": text(&total.over(&sent.units_produced), 4),
    }))
}

/// Good when something cost less than it should have.
pub(crate) fn good_or_bad(variance: &Money) -> &'static str {
    if variance.is_zero() {
        "None"
    } else if variance.is_negative() {
        "Adverse"
    } else {
        "Favorable"
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Compared {
    standard_cost: Money,
    actual_cost: Money,
}

pub fn variance_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Compared = read(payload)?;
    let variance = sent.standard_cost.minus(&sent.actual_cost);
    Ok(json!({
        "standard_cost": as_sent(&sent.standard_cost),
        "actual_cost": as_sent(&sent.actual_cost),
        "variance": as_sent(&variance),
        "interpretation": good_or_bad(&variance),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_a_rate_and_an_overhead_times_how_much() {
        let material = material_from_json(
            &json!({"standard_price_per_unit": "0.125", "standard_quantity": 300}),
        );
        assert_eq!(material.unwrap()["standard_material_cost"], json!("37.50"));
        let labour = labour_from_json(&json!({"standard_rate_per_hour": 15, "standard_hours": 40}));
        assert_eq!(labour.unwrap()["standard_labour_cost"], json!("600.00"));
        let overhead =
            overhead_from_json(&json!({"overhead_rate": 1110, "standard_activity_level": 6}));
        assert_eq!(
            overhead.unwrap()["standard_overhead_cost"],
            json!("6660.00")
        );
    }

    #[test]
    fn a_large_total_keeps_every_digit() {
        let total = total_from_json(&json!({
            "standard_direct_material": "123456789012345678901.01", "standard_direct_labour": "0.02", "standard_overhead": 0
        }));
        assert_eq!(
            total.unwrap()["total_standard_cost"],
            json!("123456789012345678901.03")
        );
    }

    #[test]
    fn the_cost_of_one_needs_units() {
        let ask = |units: i64| {
            per_unit_from_json(&json!({
                "standard_material_cost": 1000, "standard_labour_cost": 600, "standard_overhead": 3000, "units_produced": units
            }))
        };
        assert_eq!(ask(999).unwrap()["standard_cost_per_unit"], json!("4.6046"));
        assert!(ask(0).is_err());
    }

    #[test]
    fn less_than_planned_is_favorable() {
        let ask = |actual: i64| {
            variance_from_json(&json!({"standard_cost": 100, "actual_cost": actual})).unwrap()
        };
        assert_eq!(ask(90)["variance"], json!("10.00"));
        assert_eq!(ask(90)["interpretation"], json!("Favorable"));
        assert_eq!(ask(110)["interpretation"], json!("Adverse"));
        assert_eq!(ask(100)["interpretation"], json!("None"));
    }

    #[test]
    fn a_figure_nobody_sent_is_named() {
        let why = variance_from_json(&json!({"standard_cost": 100})).unwrap_err();
        assert!(why.contains("actual_cost"));
    }
}

//! What everything that was finished cost to make.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, ratio, read, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    product_id: String,
    #[serde(default)]
    department_id: String,
    #[serde(default)]
    period: String,
    direct_materials: Money,
    direct_labor: Money,
    #[serde(default)]
    direct_expenses: Money,
    #[serde(default)]
    factory_rent: Money,
    #[serde(default)]
    factory_depreciation: Money,
    #[serde(default)]
    factory_insurance: Money,
    #[serde(default)]
    factory_maintenance: Money,
    #[serde(default)]
    other_overhead: Money,
    #[serde(default)]
    wip_opening: Money,
    #[serde(default)]
    wip_closing: Money,
    units_produced: Money,
}

/// The direct costs and those of the factory, with what was half made before and without what is half made now.
pub fn calculate_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Request = read(payload)?;
    let prime = Money::sum([
        &sent.direct_materials,
        &sent.direct_labor,
        &sent.direct_expenses,
    ]);
    let overhead = Money::sum([
        &sent.factory_rent,
        &sent.factory_depreciation,
        &sent.factory_insurance,
        &sent.factory_maintenance,
        &sent.other_overhead,
    ]);
    let total = prime
        .plus(&overhead)
        .plus(&sent.wip_opening)
        .minus(&sent.wip_closing);
    Ok(json!({
        "product_id": sent.product_id,
        "department_id": sent.department_id,
        "period": sent.period,
        "direct_materials": as_sent(&sent.direct_materials),
        "direct_labor": as_sent(&sent.direct_labor),
        "direct_expenses": as_sent(&sent.direct_expenses),
        "factory_rent": as_sent(&sent.factory_rent),
        "factory_depreciation": as_sent(&sent.factory_depreciation),
        "factory_insurance": as_sent(&sent.factory_insurance),
        "factory_maintenance": as_sent(&sent.factory_maintenance),
        "other_overhead": as_sent(&sent.other_overhead),
        "wip_opening": as_sent(&sent.wip_opening),
        "wip_closing": as_sent(&sent.wip_closing),
        "units_produced": as_sent(&sent.units_produced),
        "prime_cost": as_sent(&prime),
        "total_overhead": as_sent(&overhead),
        "total_production_cost": as_sent(&total),
        "cost_per_unit": text_or_null(ratio(&total, &sent.units_produced).as_ref(), 4),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_finished_and_what_one_of_it_cost() {
        let ask = |units: i64| {
            calculate_from_json(&json!({
                "direct_materials": 20, "direct_labor": 10, "direct_expenses": 5, "factory_rent": 6, "other_overhead": 4,
                "wip_opening": 8, "wip_closing": 3, "units_produced": units
            }))
            .unwrap()
        };
        let answer = ask(4);
        assert_eq!(answer["prime_cost"], json!("35.00"));
        assert_eq!(answer["total_overhead"], json!("10.00"));
        assert_eq!(answer["total_production_cost"], json!("50.00"));
        assert_eq!(answer["cost_per_unit"], json!("12.5000"));
        assert_eq!(ask(0)["cost_per_unit"], Value::Null);
    }
}

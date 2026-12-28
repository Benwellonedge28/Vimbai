//! Making a part or buying it.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Make {
    direct_materials: Money,
    direct_labour: Money,
    variable_overhead: Money,
    #[serde(default)]
    fixed_overhead: Money,
    #[serde(default)]
    setup_cost: Money,
    #[serde(default)]
    tooling_cost: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Buy {
    unit_purchase_price: Money,
    #[serde(default)]
    ordering_cost: Money,
    #[serde(default)]
    carrying_cost_per_unit: Money,
    #[serde(default)]
    quality_inspection_cost: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    product_name: String,
    annual_volume: Money,
    make_costs: Make,
    buy_costs: Buy,
    #[serde(default)]
    opportunity_cost: Money,
    #[serde(default)]
    quality_considerations: String,
}

const TO_THINK_ABOUT: [&str; 6] = [
    "Quality control over production process",
    "Lead time and delivery reliability",
    "Supplier dependency risk",
    "Strategic core competency",
    "Capacity utilization",
    "Intellectual property protection",
];

/// What each way costs for a year. Making is advised when it costs less, before rounding, and buying otherwise.
///
/// `fixed_overhead` is only what would stop if the part were bought. `opportunity_cost` is what the room could earn instead.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let volume = &request.annual_volume;
    not_below_zero(volume, "annual_volume")?;
    let (make, buy) = (&request.make_costs, &request.buy_costs);
    let making = make
        .direct_materials
        .plus(&make.direct_labour)
        .plus(&make.variable_overhead)
        .times(volume)
        .plus(&make.fixed_overhead)
        .plus(&make.setup_cost)
        .plus(&make.tooling_cost)
        .plus(&request.opportunity_cost);
    let buying = buy
        .unit_purchase_price
        .plus(&buy.quality_inspection_cost)
        .plus(&buy.carrying_cost_per_unit)
        .times(volume)
        .plus(&buy.ordering_cost);
    let sent = Some(request.quality_considerations.as_str()).filter(|sent| !sent.is_empty());
    let factors: Vec<&str> = sent.into_iter().chain(TO_THINK_ABOUT).collect();
    Ok(json!({
        "company_id": request.company_id,
        "product_name": request.product_name,
        "annual_volume": as_sent(volume),
        "make_total_cost": text(&making, 2),
        "buy_total_cost": text(&buying, 2),
        "difference": text(&making.minus(&buying), 2),
        "recommendation": if making < buying { "MAKE" } else { "BUY" },
        "make_cost_per_unit": text_or_null(ratio(&making, volume).as_ref(), 4),
        "buy_cost_per_unit": text_or_null(ratio(&buying, volume).as_ref(), 4),
        "qualitative_factors": factors,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(volume: i64, price: &str) -> Value {
        analyse_from_json(&json!({
            "annual_volume": volume, "opportunity_cost": 100, "quality_considerations": "Tight limits",
            "make_costs": {"direct_materials": 5, "direct_labour": 4, "variable_overhead": 1, "fixed_overhead": 600, "setup_cost": 200,
                           "tooling_cost": 100},
            "buy_costs": {"unit_purchase_price": price, "ordering_cost": 300, "carrying_cost_per_unit": "0.2",
                          "quality_inspection_cost": "0.1"}
        }))
        .unwrap()
    }

    #[test]
    fn what_each_way_costs() {
        let answer = ask(1000, "10.5");
        assert_eq!(answer["make_total_cost"], json!("11000.00"));
        assert_eq!(answer["buy_total_cost"], json!("11100.00"));
        assert_eq!(answer["difference"], json!("-100.00"));
        assert_eq!(answer["recommendation"], json!("MAKE"));
        assert_eq!(answer["make_cost_per_unit"], json!("11.0000"));
        assert_eq!(answer["qualitative_factors"][0], json!("Tight limits"));
    }

    #[test]
    fn a_difference_below_a_cent_decides_and_a_tie_is_bought() {
        let close = ask(1000, "10.400001");
        assert_eq!(close["difference"], json!("0.00"));
        assert_eq!(close["recommendation"], json!("MAKE"));
        assert_eq!(ask(1000, "10.4")["recommendation"], json!("BUY"));
    }

    #[test]
    fn nothing_made_has_no_cost_for_each() {
        assert_eq!(ask(0, "10")["make_cost_per_unit"], Value::Null);
    }
}

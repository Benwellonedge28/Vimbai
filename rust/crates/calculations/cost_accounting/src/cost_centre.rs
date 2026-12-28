//! What one part of the business cost in a period.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, read};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Cost {
    cost_centre_id: String,
    period: String,
    cost_type: String,
    amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    cost_centre_id: String,
    period: String,
    #[serde(default)]
    allocated_service_costs: Money,
    costs: Vec<Cost>,
}

/// The costs of this centre in this period. A kind that is neither `direct` nor `indirect` counts as overhead, and is named
/// in `counted_as_overhead` when it is called something else.
pub fn summary_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let (mut direct, mut indirect, mut overhead) = (Money::zero(), Money::zero(), Money::zero());
    let mut other = std::collections::BTreeSet::new();
    for cost in &request.costs {
        if cost.cost_centre_id != request.cost_centre_id || cost.period != request.period {
            continue;
        }
        let part = match cost.cost_type.as_str() {
            "direct" => &mut direct,
            "indirect" => &mut indirect,
            kind => {
                if kind != "overhead" {
                    other.insert(kind);
                }
                &mut overhead
            }
        };
        *part = part.plus(&cost.amount);
    }
    let total = Money::sum([
        &direct,
        &indirect,
        &overhead,
        &request.allocated_service_costs,
    ]);
    Ok(json!({
        "cost_centre_id": request.cost_centre_id,
        "period": request.period,
        "total_direct_costs": as_sent(&direct),
        "total_indirect_costs": as_sent(&indirect),
        "total_overhead": as_sent(&overhead),
        "allocated_service_costs": as_sent(&request.allocated_service_costs),
        "total_cost": as_sent(&total),
        "counted_as_overhead": other,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_centre_in_this_period() {
        let cost = |centre: &str, period: &str, kind: &str, amount: i64| json!({"cost_centre_id": centre, "period": period, "cost_type": kind, "amount": amount});
        let answer = summary_from_json(&json!({
            "cost_centre_id": "a", "period": "2026-09", "allocated_service_costs": 25,
            "costs": [
                cost("a", "2026-09", "direct", 100), cost("a", "2026-09", "indirect", 50),
                cost("a", "2026-09", "overhead", 20), cost("a", "2026-09", "rent", 10),
                cost("b", "2026-09", "direct", 999), cost("a", "2026-10", "direct", 999)
            ]
        }))
        .unwrap();
        assert_eq!(answer["total_direct_costs"], json!("100.00"));
        assert_eq!(answer["total_overhead"], json!("30.00"));
        assert_eq!(answer["total_cost"], json!("205.00"));
        assert_eq!(answer["counted_as_overhead"], json!(["rent"]));
    }
}

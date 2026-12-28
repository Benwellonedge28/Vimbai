//! Overhead that was charged to products against what was really spent.
//!
//! Above zero is more charged than spent, or less spent than planned.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, ratio, read, text};
use vimbai_common::Money;

use crate::order_acceptance::yes_or_no;

fn status(variance: &Money) -> &'static str {
    if variance.is_zero() {
        "fully_absorbed"
    } else if variance.is_negative() {
        "under_absorbed"
    } else {
        "over_absorbed"
    }
}

fn favorable(variance: &Money) -> bool {
    *variance > Money::zero()
}

#[derive(Debug, Clone, Deserialize)]
struct Centre {
    #[serde(default)]
    cost_centre_name: String,
    #[serde(default)]
    cost_centre_id: String,
    #[serde(default)]
    period: String,
    budgeted_overhead: Money,
    actual_overhead: Money,
    budgeted_base_units: Money,
    actual_base_units: Money,
    absorption_rate: Option<Money>,
}

/// The whole difference, and the parts of it from spending and from how much was done.
///
/// Without `absorption_rate` it is the planned overhead for each planned unit, and then the two parts come to the whole.
/// `cause` is the larger part.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Centre = read(payload)?;
    let rate = match &sent.absorption_rate {
        Some(rate) => rate.clone(),
        None => ratio(&sent.budgeted_overhead, &sent.budgeted_base_units)
            .ok_or("absorption_rate is needed when no units were planned")?,
    };
    let absorbed = rate.times(&sent.actual_base_units);
    let spending = sent.budgeted_overhead.minus(&sent.actual_overhead);
    let volume = absorbed.minus(&rate.times(&sent.budgeted_base_units));
    let total = absorbed.minus(&sent.actual_overhead);
    let cause = if spending.is_zero() && volume.is_zero() {
        None
    } else if spending.abs() > volume.abs() {
        Some("overhead_spending")
    } else {
        Some("volume")
    };
    Ok(json!({
        "cost_centre_name": sent.cost_centre_name,
        "cost_centre_id": sent.cost_centre_id,
        "period": sent.period,
        "budgeted_overhead": as_sent(&sent.budgeted_overhead),
        "actual_overhead": as_sent(&sent.actual_overhead),
        "budgeted_base_units": as_sent(&sent.budgeted_base_units),
        "actual_base_units": as_sent(&sent.actual_base_units),
        "absorption_rate": text(&rate, 4),
        "overhead_absorbed": text(&absorbed, 2),
        "over_absorption": text(&total.max_zero(), 2),
        "under_absorption": text(&total.negate().max_zero(), 2),
        "spending_variance": text(&spending, 2),
        "spending_favorable": favorable(&spending),
        "volume_variance": text(&volume, 2),
        "volume_favorable": favorable(&volume),
        "total_variance": text(&total, 2),
        "status": status(&total),
        "cause": cause,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Absorbed {
    overhead_absorbed: Money,
    actual_overhead: Money,
}

pub fn over_or_under_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Absorbed = read(payload)?;
    let variance = sent.overhead_absorbed.minus(&sent.actual_overhead);
    let by = variance.abs().to_every_place();
    let interpretation = match status(&variance) {
        "over_absorbed" => format!("Overhead was over absorbed by {by}"),
        "under_absorbed" => format!("Overhead was under absorbed by {by}"),
        _ => "All the overhead was absorbed, and no more".to_string(),
    };
    Ok(json!({
        "overhead_absorbed": as_sent(&sent.overhead_absorbed),
        "actual_overhead": as_sent(&sent.actual_overhead),
        "variance": as_sent(&variance),
        "status": status(&variance),
        "interpretation": interpretation,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Capacity {
    absorption_rate: Money,
    budgeted_capacity: Money,
    actual_capacity: Money,
}

/// What it costs to have room or machines that are not used.
pub fn capacity_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Capacity = read(payload)?;
    let idle = sent.budgeted_capacity.minus(&sent.actual_capacity);
    let variance = idle.negate().times(&sent.absorption_rate);
    Ok(json!({
        "absorption_rate": as_sent(&sent.absorption_rate),
        "budgeted_capacity": as_sent(&sent.budgeted_capacity),
        "actual_capacity": as_sent(&sent.actual_capacity),
        "idle_capacity": as_sent(&idle),
        "capacity_variance": text(&variance, 2),
        "is_favorable": favorable(&variance),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Difference {
    #[serde(default)]
    over_absorption: Money,
    #[serde(default)]
    under_absorption: Money,
    #[serde(deserialize_with = "yes_or_no")]
    write_off_to_costing: bool,
}

/// What to do with the difference. Nothing is written off here.
pub fn treatment_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Difference = read(payload)?;
    not_below_zero(&sent.over_absorption, "over_absorption")?;
    not_below_zero(&sent.under_absorption, "under_absorption")?;
    let net = sent.over_absorption.minus(&sent.under_absorption);
    let recommendation = match status(&net) {
        "over_absorbed" => "Reduce the cost of production",
        "under_absorbed" => "Write it off to the profit and loss, or carry it forward",
        _ => "Nothing is left to treat",
    };
    Ok(json!({
        "over_absorption": as_sent(&sent.over_absorption),
        "under_absorption": as_sent(&sent.under_absorption),
        "net_variance": as_sent(&net),
        "treatment": if sent.write_off_to_costing {
            "write_off_to_costing_profit_loss"
        } else {
            "carry_forward_in_costing_records"
        },
        "recommendation": recommendation,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(spent: i64, done: i64) -> Value {
        analyse_from_json(&json!({
            "budgeted_overhead": 1000, "actual_overhead": spent, "budgeted_base_units": 100, "actual_base_units": done
        }))
        .unwrap()
    }

    #[test]
    fn spending_and_volume_come_to_the_whole() {
        let answer = ask(1050, 80);
        assert_eq!(answer["absorption_rate"], json!("10.0000"));
        assert_eq!(answer["overhead_absorbed"], json!("800.00"));
        assert_eq!(answer["spending_variance"], json!("-50.00"));
        assert_eq!(answer["volume_variance"], json!("-200.00"));
        assert_eq!(answer["total_variance"], json!("-250.00"));
        assert_eq!(answer["under_absorption"], json!("250.00"));
        assert_eq!(answer["over_absorption"], json!("0.00"));
        assert_eq!(answer["status"], json!("under_absorbed"));
        assert_eq!(answer["cause"], json!("volume"));
    }

    #[test]
    fn the_larger_part_is_the_cause() {
        let answer = ask(700, 110);
        assert_eq!(answer["status"], json!("over_absorbed"));
        assert_eq!(answer["cause"], json!("overhead_spending"));
        assert_eq!(answer["spending_favorable"], json!(true));
        assert_eq!(answer["volume_favorable"], json!(true));
    }

    #[test]
    fn as_planned_is_neither_over_nor_under() {
        let answer = ask(1000, 100);
        assert_eq!(answer["status"], json!("fully_absorbed"));
        assert_eq!(answer["cause"], Value::Null);
        let simple =
            over_or_under_from_json(&json!({"overhead_absorbed": 5, "actual_overhead": 5}));
        assert_eq!(simple.unwrap()["status"], json!("fully_absorbed"));
    }

    #[test]
    fn a_rate_is_needed_when_no_units_were_planned() {
        let mut asked = json!({
            "budgeted_overhead": 1000, "actual_overhead": 90, "budgeted_base_units": 0, "actual_base_units": 10
        });
        assert!(analyse_from_json(&asked).is_err());
        asked["absorption_rate"] = json!("9.5");
        assert_eq!(
            analyse_from_json(&asked).unwrap()["total_variance"],
            json!("5.00")
        );
    }

    #[test]
    fn more_or_less_than_was_spent() {
        let ask = |absorbed: &str| {
            over_or_under_from_json(&json!({"overhead_absorbed": absorbed, "actual_overhead": 100}))
                .unwrap()
        };
        assert_eq!(
            ask("110.5")["interpretation"],
            json!("Overhead was over absorbed by 10.50")
        );
        assert_eq!(ask("90")["variance"], json!("-10.00"));
        assert_eq!(ask("90")["status"], json!("under_absorbed"));
    }

    #[test]
    fn room_that_is_not_used() {
        let answer = capacity_from_json(
            &json!({"absorption_rate": 5, "budgeted_capacity": 10, "actual_capacity": 8}),
        )
        .unwrap();
        assert_eq!(answer["idle_capacity"], json!("2.00"));
        assert_eq!(answer["capacity_variance"], json!("-10.00"));
        assert_eq!(answer["is_favorable"], json!(false));
    }

    #[test]
    fn what_to_do_with_the_difference() {
        let answer = treatment_from_json(
            &json!({"over_absorption": 5, "under_absorption": 8, "write_off_to_costing": true}),
        )
        .unwrap();
        assert_eq!(answer["net_variance"], json!("-3.00"));
        assert_eq!(
            answer["treatment"],
            json!("write_off_to_costing_profit_loss")
        );
        assert!(answer["recommendation"]
            .as_str()
            .unwrap()
            .starts_with("Write it off"));
        assert!(treatment_from_json(&json!({"over_absorption": 5})).is_err());
    }
}

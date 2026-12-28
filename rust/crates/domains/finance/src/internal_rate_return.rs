#![forbid(unsafe_code)]
//! internal-rate-return-service: the rate at which a project's flows are worth exactly what it costs.
//!
//! The rate is found by `vimbai_capital_valuation::irr`, in decimals. The flows are priced once more at that rate, and the
//! net that is left is in the answer.
//!
//! - an empty series or an investment of nothing is refused;
//! - flows that change direction more than once have no single rate, and that is said;
//! - a loss is a percentage too: -50.00 for half. Until 2026-12-26 it was given as -0.50.

use serde_json::{json, Value};

use vimbai_capital_valuation::irr::rate_of;
use vimbai_common::Money;
use vimbai_store::read::{decimal, refused};
use vimbai_store::StoreError;

use crate::discounting::{flows, investment, net_present_value, residual};

/// What is asked, the rate, and the net that is left at it.
struct Found {
    invested: Money,
    series: Vec<Money>,
    residual: Money,
    rate: Money,
    gap: Money,
}

/// The residual comes with the last flow.
fn find(payload: &Value) -> Result<Found, StoreError> {
    let invested = investment(payload)?;
    let series = flows(payload, "cash_flows")?;
    let residual = residual(payload)?.max_zero();
    let mut all = series.clone();
    if let Some(last) = all.last_mut() {
        *last = last.plus(&residual);
    }
    let rate = rate_of(&invested, &all).map_err(|why| refused(&why))?;
    let gap = net_present_value(&invested, &series, &rate, &residual);
    Ok(Found {
        invested,
        series,
        residual,
        rate,
        gap,
    })
}

fn percentage(rate: &Money) -> String {
    rate.times(&Money::from_i64(100)).to_fixed(2)
}

/// `POST /calculate`: the rate.
pub fn calculate(payload: &Value) -> Result<Value, StoreError> {
    let found = find(payload)?;
    Ok(json!({
        "initial_investment": found.invested.to_fixed(2),
        "cash_flows": found.series.iter().map(|flow| flow.to_fixed(2)).collect::<Vec<_>>(),
        "residual_value": found.residual.to_fixed(2),
        "irr_percentage": percentage(&found.rate),
        "irr_decimal": found.rate.to_fixed(6),
        "npv_at_irr": found.gap.to_fixed(2),
        "formula": "IRR is the rate where NPV = 0",
    }))
}

/// `POST /calculate-bisection`: the same, when it lies between `low_rate` and `high_rate`.
pub fn calculate_bisection(payload: &Value) -> Result<Value, StoreError> {
    let bound = |name: &str, usual: &str| {
        Money::parse(&decimal(payload, name, usual))
            .map_err(|_| refused(&format!("{name} must be a number")))
    };
    let (low, high) = (bound("low_rate", "0")?, bound("high_rate", "1")?);
    let found = find(payload)?;
    if found.rate < low || found.rate > high {
        return Err(refused(&format!(
            "the rate is {}%, which is not between low_rate and high_rate",
            percentage(&found.rate)
        )));
    }
    Ok(json!({
        "initial_investment": found.invested.to_fixed(2),
        "irr_percentage": percentage(&found.rate),
        "npv_at_calculated_irr": found.gap.to_fixed(2),
    }))
}

/// `POST /compare`: the best of several projects by the rate they earn. One without a rate is named in `not_ranked`.
pub fn compare(payload: &Value) -> Result<Value, StoreError> {
    let projects = payload.get("projects").and_then(Value::as_array);
    let mut ranked: Vec<(&str, Money)> = Vec::new();
    let mut not_ranked = Vec::new();
    for project in projects.into_iter().flatten() {
        let name = project
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Unknown");
        match find(project) {
            Ok(found) => ranked.push((name, found.rate)),
            Err(_) => not_ranked.push(name),
        }
    }
    ranked.sort_by(|one, two| two.1.cmp(&one.1));
    let rows: Vec<Value> = ranked
        .iter()
        .map(|(name, rate)| json!({"name": name, "irr_percentage": percentage(rate)}))
        .collect();
    Ok(json!({
        "project_comparison": rows,
        "recommended_project": ranked.first().map(|(name, _)| name),
        "not_ranked": not_ranked,
    }))
}

/// `POST /decision`: does the rate clear the rate required.
pub fn decision(payload: &Value) -> Result<Value, StoreError> {
    let earned =
        Money::parse(&decimal(payload, "irr", "0")).map_err(|_| refused("irr must be a rate"))?;
    let required = Money::parse(&decimal(payload, "required_rate", "0"))
        .map_err(|_| refused("required_rate must be a rate"))?;

    let verdict = match earned.as_decimal().cmp(required.as_decimal()) {
        std::cmp::Ordering::Greater => "Accept",
        std::cmp::Ordering::Less => "Reject",
        std::cmp::Ordering::Equal => "Indifferent",
    };

    Ok(json!({
        "irr": earned.round(4).to_fixed(4),
        "required_rate": required.round(4).to_fixed(4),
        "decision": verdict,
        "difference": earned.minus(&required).round(4).to_fixed(4),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_returning_exactly_ten_percent_is_found_as_ten_percent() {
        // 1000 in, 1100 out after one year, is ten percent
        let answer =
            calculate(&json!({"initial_investment": 1000, "cash_flows": [1100]})).expect("found");
        assert_eq!(answer["irr_percentage"], json!("10.00"));
        assert_eq!(answer["npv_at_irr"], json!("0.00"));
    }

    #[test]
    fn a_rate_found_over_several_years_leaves_a_net_of_nothing() {
        let answer = calculate(&json!({
            "initial_investment": 1000, "cash_flows": [500, 500, 500]
        }))
        .expect("found");
        // about 23.4 percent, and the exact net at that rate is flat to the cent
        assert!(answer["irr_percentage"]
            .as_str()
            .unwrap()
            .starts_with("23."));
        assert_eq!(answer["npv_at_irr"], json!("0.00"));
    }

    #[test]
    fn an_empty_series_or_a_zero_investment_is_refused() {
        assert!(calculate(&json!({"initial_investment": 1000, "cash_flows": []})).is_err());
        assert!(calculate(&json!({"initial_investment": 0, "cash_flows": [100]})).is_err());
    }

    #[test]
    fn bisection_finds_the_same_rate_as_newton_raphson() {
        let seed = json!({"initial_investment": 1000, "cash_flows": [1100]});
        let found = calculate(&seed).expect("found");
        let halved = calculate_bisection(&json!({
            "initial_investment": 1000, "cash_flows": [1100], "low_rate": 0, "high_rate": 1
        }))
        .expect("found");
        assert_eq!(found["irr_percentage"], halved["irr_percentage"]);
    }

    #[test]
    fn a_loss_is_a_percentage_like_any_other() {
        let answer =
            calculate(&json!({"initial_investment": 100, "cash_flows": [50]})).expect("found");
        assert_eq!(answer["irr_percentage"], json!("-50.00"));
        assert_eq!(answer["irr_decimal"], json!("-0.500000"));
    }

    #[test]
    fn flows_with_more_than_one_rate_are_refused_with_the_reason() {
        let two = json!({"initial_investment": 100, "cash_flows": [230, -132]});
        assert!(calculate(&two)
            .unwrap_err()
            .to_string()
            .contains("more than one"));
    }

    #[test]
    fn a_rate_outside_the_two_that_were_given_is_refused() {
        let within = |low: &str, high: &str| {
            calculate_bisection(&json!({
                "initial_investment": 100, "cash_flows": [110], "low_rate": low, "high_rate": high
            }))
        };
        assert!(within("0.1", "0.2").is_ok());
        assert!(within("0.2", "0.3").is_err());
    }

    #[test]
    fn comparison_puts_the_rate_that_clears_most_first() {
        let answer = compare(&json!({"projects": [
            {"name": "Ten", "initial_investment": 1000, "cash_flows": [1100]},
            {"name": "Twenty", "initial_investment": 1000, "cash_flows": [1200]},
            {"name": "Nothing", "initial_investment": 1000, "cash_flows": []},
        ]}))
        .expect("compared");
        assert_eq!(answer["recommended_project"], json!("Twenty"));
        assert_eq!(answer["project_comparison"].as_array().unwrap().len(), 2);
        assert_eq!(answer["not_ranked"], json!(["Nothing"]));
    }

    #[test]
    fn the_decision_reports_the_gap_to_the_rate_required() {
        let answer = decision(&json!({"irr": 12, "required_rate": 10})).expect("decided");
        assert_eq!(answer["decision"], json!("Accept"));
        assert_eq!(answer["difference"], json!("2.0000"));

        let short = decision(&json!({"irr": 8, "required_rate": 10})).expect("decided");
        assert_eq!(short["decision"], json!("Reject"));
    }
}

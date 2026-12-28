//! What something costs from the day it is planned to the day it is thrown away.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_capital_valuation::time_value::{annuity, periods, worth_today, MOST_PERIODS};
use vimbai_common::figures::{as_sent, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Phase {
    phase: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    duration_years: Money,
    #[serde(default)]
    annual_cost: Money,
    #[serde(default)]
    one_time_cost: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Model {
    asset_name: String,
    #[serde(default)]
    description: String,
    phases: Vec<Phase>,
}

struct Cost {
    total: Money,
    years: u32,
    /// Both need a discount rate.
    today: Option<Money>,
    each_year: Option<Money>,
}

/// The phases follow each other. A one-time cost is paid when its phase begins, and a yearly one at the end of each year.
fn cost(model: &Model, rate: Option<&Money>) -> Result<Cost, String> {
    let named = |why: String| format!("{}: {why}", model.asset_name);
    let mut years = 0;
    let mut total = Money::zero();
    let mut today = Money::zero();
    for phase in &model.phases {
        let lasts = periods(&phase.duration_years, "duration_years").map_err(named)?;
        total = total
            .plus(&phase.one_time_cost)
            .plus(&phase.annual_cost.times(&phase.duration_years));
        if let Some(rate) = rate {
            let at_its_start = phase
                .annual_cost
                .times(&annuity(rate, lasts).map_err(named)?)
                .plus(&phase.one_time_cost);
            today = today.plus(&worth_today(&at_its_start, rate, years).map_err(named)?);
        }
        years += lasts;
        if years > MOST_PERIODS {
            return Err(named(format!(
                "at most {MOST_PERIODS} years can be counted"
            )));
        }
    }
    let each_year = match rate {
        Some(rate) => ratio(&today, &annuity(rate, years).map_err(named)?),
        None => None,
    };
    Ok(Cost {
        total,
        years,
        today: rate.map(|_| today),
        each_year,
    })
}

fn answer(model: &Model, cost: &Cost, rate: Option<&Money>) -> Value {
    let phases: Vec<Value> = model
        .phases
        .iter()
        .map(|phase| {
            json!({
                "phase": phase.phase,
                "description": phase.description,
                "duration_years": phase.duration_years.to_fixed(0),
                "annual_cost": as_sent(&phase.annual_cost),
                "one_time_cost": as_sent(&phase.one_time_cost),
            })
        })
        .collect();
    let years = Money::from_u64(u64::from(cost.years));
    json!({
        "asset_name": model.asset_name,
        "description": model.description,
        "phases": phases,
        "years": cost.years,
        "total_lifecycle_cost": text(&cost.total, 2),
        "average_annual_cost": text_or_null(ratio(&cost.total, &years).as_ref(), 2),
        "discount_rate": rate.map(Money::to_every_place),
        "present_cost": text_or_null(cost.today.as_ref(), 2),
        "annual_equivalent_cost": text_or_null(cost.each_year.as_ref(), 2),
        "missing_figures": if rate.is_none() { vec!["discount_rate"] } else { vec![] },
    })
}

#[derive(Debug, Clone, Deserialize)]
struct One {
    #[serde(flatten)]
    model: Model,
    discount_rate: Option<Money>,
}

/// All it costs, what that is worth today, and the same amount every year that is worth as much.
///
/// Until 2026-12-27 the rate was read and not used, and the yearly amount was the total over the years.
pub fn calculate_from_json(payload: &Value) -> Result<Value, String> {
    let request: One = read(payload)?;
    let rate = request.discount_rate.as_ref();
    Ok(answer(&request.model, &cost(&request.model, rate)?, rate))
}

#[derive(Debug, Clone, Deserialize)]
struct Several {
    models: Vec<Model>,
    discount_rate: Money,
}

/// Several things that do the same work. The cheapest is the one that costs the least each year, because one that is
/// replaced sooner costs less in all without being cheaper. The first of two that cost the same is taken.
pub fn compare_from_json(payload: &Value) -> Result<Value, String> {
    let request: Several = read(payload)?;
    let rate = Some(&request.discount_rate);
    let mut rows = Vec::with_capacity(request.models.len());
    let mut cheapest: Option<(usize, Money)> = None;
    for (index, model) in request.models.iter().enumerate() {
        let cost = cost(model, rate)?;
        if let Some(each_year) = &cost.each_year {
            if cheapest.as_ref().is_none_or(|(_, least)| each_year < least) {
                cheapest = Some((index, each_year.clone()));
            }
        }
        rows.push(json!({
            "model_index": index,
            "asset_name": model.asset_name,
            "years": cost.years,
            "total_lifecycle_cost": text(&cost.total, 2),
            "present_cost": text_or_null(cost.today.as_ref(), 2),
            "annual_equivalent_cost": text_or_null(cost.each_year.as_ref(), 2),
        }));
    }
    Ok(json!({
        "comparison": rows,
        "lowest_cost_model": cheapest.map(|(index, _)| index),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(price: i64, years: i64, yearly: i64) -> Value {
        json!({"asset_name": "Machine", "phases": [
            {"phase": "buying", "one_time_cost": price},
            {"phase": "use", "duration_years": years, "annual_cost": yearly},
            {"phase": "disposal", "one_time_cost": 121}
        ]})
    }

    #[test]
    fn money_later_costs_less_today() {
        let mut asked = machine(1000, 2, 210);
        asked["discount_rate"] = json!("0.1");
        let answer = calculate_from_json(&asked).unwrap();
        assert_eq!(answer["total_lifecycle_cost"], json!("1541.00"));
        assert_eq!(answer["average_annual_cost"], json!("770.50"));
        // 1000 + 210/1.1 + 210/1.21 + 121/1.21, and that over 1/1.1 + 1/1.21
        assert_eq!(answer["present_cost"], json!("1464.46"));
        assert_eq!(answer["annual_equivalent_cost"], json!("843.81"));
    }

    #[test]
    fn without_a_rate_only_the_total_is_known() {
        let answer = calculate_from_json(&machine(1000, 2, 210)).unwrap();
        assert_eq!(answer["total_lifecycle_cost"], json!("1541.00"));
        assert_eq!(answer["annual_equivalent_cost"], Value::Null);
        assert_eq!(answer["missing_figures"], json!(["discount_rate"]));
    }

    #[test]
    fn what_lasts_longer_can_be_cheaper() {
        let answer = compare_from_json(&json!({
            "discount_rate": 0, "models": [machine(1000, 2, 100), machine(1500, 5, 100)]
        }))
        .unwrap();
        assert_eq!(
            answer["comparison"][0]["total_lifecycle_cost"],
            json!("1321.00")
        );
        assert_eq!(
            answer["comparison"][0]["annual_equivalent_cost"],
            json!("660.50")
        );
        assert_eq!(
            answer["comparison"][1]["annual_equivalent_cost"],
            json!("424.20")
        );
        assert_eq!(answer["lowest_cost_model"], json!(1));
    }

    #[test]
    fn something_that_lasts_no_time_has_no_cost_a_year() {
        let answer = calculate_from_json(
            &json!({"asset_name": "Idea", "phases": [], "discount_rate": "0.1"}),
        )
        .unwrap();
        assert_eq!(answer["average_annual_cost"], Value::Null);
        assert_eq!(answer["annual_equivalent_cost"], Value::Null);
        assert!(calculate_from_json(&machine(1, -1, 1)).is_err());
    }
}

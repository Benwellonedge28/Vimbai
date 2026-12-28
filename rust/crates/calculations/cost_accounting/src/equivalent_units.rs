//! What goods that are partly made have cost.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{from_zero_to, not_below_zero, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum Method {
    WeightedAverage,
    Fifo,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    department: String,
    #[serde(default)]
    period: String,
    method: Method,
    units_completed: Money,
    beginning_wip_units: Money,
    beginning_wip_completion_materials: Money,
    beginning_wip_completion_conversion: Money,
    ending_wip_units: Money,
    ending_wip_completion_materials: Money,
    ending_wip_completion_conversion: Money,
    materials_cost_beginning: Money,
    materials_cost_added: Money,
    conversion_cost_beginning: Money,
    conversion_cost_added: Money,
}

/// Materials, or the work done on them.
struct Side {
    /// Whole units the work of the period comes to.
    units: Money,
    each: Option<Money>,
    ending: Option<Money>,
    all: Money,
}

impl Side {
    fn of(
        request: &Request,
        begun: &Money,
        left: &Money,
        before: &Money,
        added: &Money,
    ) -> Result<Self, String> {
        let left = request.ending_wip_units.times(left);
        let units = request.units_completed.plus(&left);
        // first in, first out: the work of the last period is not work of this one
        let (units, cost) = match request.method {
            Method::WeightedAverage => (units, before.plus(added)),
            Method::Fifo => (
                units.minus(&request.beginning_wip_units.times(begun)),
                added.clone(),
            ),
        };
        if units.is_negative() {
            return Err(
                "fewer units were completed than the work begun before comes to".to_string(),
            );
        }
        let ending = if left.is_zero() {
            Some(Money::zero())
        } else {
            ratio(&left.times(&cost), &units)
        };
        Ok(Self {
            each: ratio(&cost, &units),
            units,
            ending,
            all: before.plus(added),
        })
    }
}

/// `POST /calculate`: the units and what one cost, and how the money is shared between finished and unfinished goods.
///
/// All the money goes somewhere: what is finished cost everything that is not in the goods left over. First in, first out,
/// that is what had been spent on the goods begun before, and the work of this period. Until 2026-12-27 the money spent
/// before was left out of the finished goods with that method.
pub fn equivalent_units_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    for (amount, name) in [
        (&request.units_completed, "units_completed"),
        (&request.beginning_wip_units, "beginning_wip_units"),
        (&request.ending_wip_units, "ending_wip_units"),
        (
            &request.materials_cost_beginning,
            "materials_cost_beginning",
        ),
        (&request.materials_cost_added, "materials_cost_added"),
        (
            &request.conversion_cost_beginning,
            "conversion_cost_beginning",
        ),
        (&request.conversion_cost_added, "conversion_cost_added"),
    ] {
        not_below_zero(amount, name)?;
    }
    for (part, name) in [
        (
            &request.beginning_wip_completion_materials,
            "beginning_wip_completion_materials",
        ),
        (
            &request.beginning_wip_completion_conversion,
            "beginning_wip_completion_conversion",
        ),
        (
            &request.ending_wip_completion_materials,
            "ending_wip_completion_materials",
        ),
        (
            &request.ending_wip_completion_conversion,
            "ending_wip_completion_conversion",
        ),
    ] {
        from_zero_to(part, 1, name)?;
    }
    let materials = Side::of(
        &request,
        &request.beginning_wip_completion_materials,
        &request.ending_wip_completion_materials,
        &request.materials_cost_beginning,
        &request.materials_cost_added,
    )?;
    let conversion = Side::of(
        &request,
        &request.beginning_wip_completion_conversion,
        &request.ending_wip_completion_conversion,
        &request.conversion_cost_beginning,
        &request.conversion_cost_added,
    )?;
    let each = both(&materials.each, &conversion.each);
    let ending = both(&materials.ending, &conversion.ending).map(|ending| ending.round(2));
    let completed = ending
        .as_ref()
        .map(|ending| materials.all.plus(&conversion.all).minus(ending));
    Ok(json!({
        "company_id": request.company_id,
        "department": request.department,
        "period": request.period,
        "method": request.method,
        "equivalent_units_materials": text(&materials.units, 4),
        "equivalent_units_conversion": text(&conversion.units, 4),
        "cost_per_unit_materials": text_or_null(materials.each.as_ref(), 4),
        "cost_per_unit_conversion": text_or_null(conversion.each.as_ref(), 4),
        "cost_per_unit_total": text_or_null(each.as_ref(), 4),
        "cost_of_completed": text_or_null(completed.as_ref(), 2),
        "cost_of_ending_wip": text_or_null(ending.as_ref(), 2),
    }))
}

fn both(one: &Option<Money>, two: &Option<Money>) -> Option<Money> {
    Some(one.as_ref()?.plus(two.as_ref()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(method: &str) -> Value {
        json!({
            "method": method, "units_completed": 10000,
            "beginning_wip_units": 2000, "beginning_wip_completion_materials": 1, "beginning_wip_completion_conversion": "0.4",
            "ending_wip_units": 1000, "ending_wip_completion_materials": 1, "ending_wip_completion_conversion": "0.5",
            "materials_cost_beginning": 9500, "materials_cost_added": 40500,
            "conversion_cost_beginning": 4100, "conversion_cost_added": 40000
        })
    }

    #[test]
    fn the_average_takes_all_the_money_there_is() {
        let answer = equivalent_units_from_json(&ask("weighted_average")).unwrap();
        assert_eq!(answer["equivalent_units_materials"], json!("11000.0000"));
        assert_eq!(answer["equivalent_units_conversion"], json!("10500.0000"));
        assert_eq!(answer["cost_per_unit_materials"], json!("4.5455"));
        assert_eq!(answer["cost_per_unit_conversion"], json!("4.2000"));
        // 1000 x 50000/11000 + 500 x 4.2
        assert_eq!(answer["cost_of_ending_wip"], json!("6645.45"));
        assert_eq!(answer["cost_of_completed"], json!("87454.55"));
    }

    #[test]
    fn first_in_first_out_keeps_the_money_spent_before() {
        let answer = equivalent_units_from_json(&ask("fifo")).unwrap();
        assert_eq!(answer["equivalent_units_materials"], json!("9000.0000"));
        assert_eq!(answer["equivalent_units_conversion"], json!("9700.0000"));
        assert_eq!(answer["cost_per_unit_materials"], json!("4.5000"));
        // 1000 x 4.5 + 500 x 40000/9700
        assert_eq!(answer["cost_of_ending_wip"], json!("6561.86"));
        // 13600 from before, 8000 x 4.5 and 9200 x 40000/9700; together with the rest it is all 94100
        assert_eq!(answer["cost_of_completed"], json!("87538.14"));
    }

    #[test]
    fn money_without_any_work_is_not_shared_out() {
        let mut nothing = ask("fifo");
        for name in [
            "units_completed",
            "beginning_wip_units",
            "ending_wip_completion_conversion",
        ] {
            nothing[name] = json!(0);
        }
        let answer = equivalent_units_from_json(&nothing).unwrap();
        assert_eq!(answer["cost_per_unit_conversion"], Value::Null);
        assert_eq!(answer["cost_per_unit_total"], Value::Null);
        assert_eq!(answer["cost_per_unit_materials"], json!("40.5000"));
    }

    #[test]
    fn more_than_whole_or_less_than_nothing_is_refused() {
        let with = |name: &str, value: Value| {
            let mut asked = ask("fifo");
            asked[name] = value;
            equivalent_units_from_json(&asked)
        };
        assert!(with("ending_wip_completion_materials", json!(50)).is_err());
        assert!(with("ending_wip_units", json!(-1)).is_err());
        assert!(with("units_completed", json!(500)).is_err());
        assert!(with("method", json!("lifo")).is_err());
    }
}

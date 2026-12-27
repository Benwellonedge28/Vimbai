//! What a job cost, and what a product cost against its standard.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, ratio, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Additional {
    amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Job {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    job_id: String,
    #[serde(default)]
    job_name: String,
    direct_materials: Money,
    direct_labour: Money,
    direct_labour_hours: Money,
    overhead_rate: Money,
    units_produced: Money,
    #[serde(default)]
    additional_costs: Vec<Additional>,
}

/// Direct costs, the overhead for the hours worked, and anything else. A job without units has no cost for each.
pub fn job_cost_from_json(payload: &Value) -> Result<Value, String> {
    let job: Job = read(payload)?;
    not_below_zero(&job.units_produced, "units_produced")?;
    let overhead = job.direct_labour_hours.times(&job.overhead_rate);
    let additional = Money::sum(job.additional_costs.iter().map(|cost| &cost.amount));
    let total = Money::sum([
        &job.direct_materials,
        &job.direct_labour,
        &overhead,
        &additional,
    ]);
    let materials = as_sent(&job.direct_materials);
    let labour = as_sent(&job.direct_labour);
    let (overhead, additional) = (text(&overhead, 2), as_sent(&additional));
    Ok(json!({
        "company_id": job.company_id,
        "job_id": job.job_id,
        "job_name": job.job_name,
        "direct_materials": materials,
        "direct_labour": labour,
        "applied_overhead": overhead,
        "additional_costs": additional,
        "total_cost": text(&total, 2),
        "cost_per_unit": text_or_null(ratio(&total, &job.units_produced).as_ref(), 4),
        "cost_breakdown": {
            "direct_materials": materials,
            "direct_labour": labour,
            "applied_overhead": overhead,
            "additional_costs": additional,
            "total": text(&total, 2),
        },
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Standards {
    direct_materials_std: Money,
    direct_labor_std: Money,
    overhead_std: Money,
    units_produced: Money,
    actual_materials: Money,
    actual_labor: Money,
    actual_overhead: Money,
}

/// What was spent less what that many units should have cost, so above zero is too much.
pub fn standards_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Standards = read(payload)?;
    let units = &sent.units_produced;
    not_below_zero(units, "units_produced")?;
    let over = |spent: &Money, standard: &Money| spent.minus(&standard.times(units));
    let material = over(&sent.actual_materials, &sent.direct_materials_std);
    let labour = over(&sent.actual_labor, &sent.direct_labor_std);
    let overhead = over(&sent.actual_overhead, &sent.overhead_std);
    let total = Money::sum([&material, &labour, &overhead]);
    let standard = Money::sum([
        &sent.direct_materials_std,
        &sent.direct_labor_std,
        &sent.overhead_std,
    ]);
    let actual = Money::sum([
        &sent.actual_materials,
        &sent.actual_labor,
        &sent.actual_overhead,
    ]);
    Ok(json!({
        "standard_cost_per_unit": as_sent(&standard),
        "actual_cost_per_unit": text_or_null(ratio(&actual, units).as_ref(), 4),
        "material_variance": text(&material, 2),
        "labor_variance": text(&labour, 2),
        "overhead_variance": text(&overhead, 2),
        "total_variance": text(&total, 2),
        "favorable": total <= Money::zero(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_a_job_took() {
        let ask = |units: i64| {
            job_cost_from_json(&json!({
                "direct_materials": 100, "direct_labour": 50, "direct_labour_hours": 4, "overhead_rate": 5, "units_produced": units,
                "additional_costs": [{"description": "permit", "amount": 25}, {"amount": 5}]
            }))
            .unwrap()
        };
        assert_eq!(ask(10)["applied_overhead"], json!("20.00"));
        assert_eq!(ask(10)["total_cost"], json!("200.00"));
        assert_eq!(ask(10)["cost_per_unit"], json!("20.0000"));
        assert_eq!(ask(0)["cost_per_unit"], Value::Null);
    }

    #[test]
    fn more_than_the_standard_is_above_zero() {
        let answer = standards_from_json(&json!({
            "direct_materials_std": 10, "direct_labor_std": 5, "overhead_std": 3, "units_produced": 10,
            "actual_materials": 120, "actual_labor": 45, "actual_overhead": 30
        }))
        .unwrap();
        assert_eq!(answer["standard_cost_per_unit"], json!("18.00"));
        assert_eq!(answer["actual_cost_per_unit"], json!("19.5000"));
        assert_eq!(answer["material_variance"], json!("20.00"));
        assert_eq!(answer["labor_variance"], json!("-5.00"));
        assert_eq!(answer["total_variance"], json!("15.00"));
        assert_eq!(answer["favorable"], json!(false));
    }
}

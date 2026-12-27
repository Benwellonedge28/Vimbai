#![forbid(unsafe_code)]
//! Labour variances, ported from labour-rate-variance-service,
//! labour-efficiency-variance-service, labour-cost-variance-service and
//! variance-service `/labour-variance`.
//!
//! Formulas (parity with the Python services):
//!
//! 1. Rate Variance = (Standard Rate - Actual Rate) x Actual Hours
//! 2. Efficiency Variance = (Standard Hours - Actual Hours) x Standard Rate
//!    (when standard_hours is zero, expected hours = actual_output x
//!    standard_hours_per_unit is used instead)
//! 3. Idle Time Variance = -(Idle Hours x Standard Rate)
//! 4. Department cost-variance analysis (labour-cost service) uses the
//!    *cost* sign convention (rate = (AR - SR) x AH) and per-department
//!    standard hours flexed to actual output.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::figures::read;
use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabourVarianceInput {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub period: String,
    pub standard_rate: Money,
    pub actual_rate: Money,
    pub standard_hours: Money,
    pub actual_hours: Money,
    #[serde(default)]
    pub idle_hours: Money,
    #[serde(default)]
    pub standard_hours_per_unit: Money,
    #[serde(default)]
    pub actual_output: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct LabourVarianceOutput {
    pub company_id: String,
    pub department: String,
    pub period: String,
    #[serde(serialize_with = "two_places")]
    pub rate_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub efficiency_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub idle_time_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_variance: Money,
    pub favourable: bool,
    pub analysis: std::collections::BTreeMap<String, String>,
}

/// Rate variance (labour-rate service): `(SR - AR) x AH`.
/// A positive result means paying below standard (favourable).
pub fn labour_rate_variance(
    standard_rate: &Money,
    actual_rate: &Money,
    actual_hours: &Money,
) -> Money {
    standard_rate.minus(actual_rate).times(actual_hours)
}

/// Full single-department labour variance (labour-efficiency service).
pub fn labour_variance(input: &LabourVarianceInput) -> LabourVarianceOutput {
    let expected_hours = if input.standard_hours.is_zero() {
        input.actual_output.times(&input.standard_hours_per_unit)
    } else {
        input.standard_hours.clone()
    };

    let rate_var = labour_rate_variance(
        &input.standard_rate,
        &input.actual_rate,
        &input.actual_hours,
    );
    let eff_var = expected_hours
        .minus(&input.actual_hours)
        .times(&input.standard_rate);
    let idle_var = input.idle_hours.times(&input.standard_rate).negate();
    let total = rate_var.plus(&eff_var).plus(&idle_var);

    let mut analysis = std::collections::BTreeMap::new();
    if rate_var.is_negative() {
        analysis.insert(
            "rate".to_string(),
            format!(
                "Unfavourable: paying {} vs standard {} - negotiate or review pay scales",
                input.actual_rate.to_every_place(),
                input.standard_rate.to_every_place()
            ),
        );
    } else {
        analysis.insert(
            "rate".to_string(),
            "Favourable: paying below standard rate".to_string(),
        );
    }
    if eff_var.is_negative() {
        analysis.insert(
            "efficiency".to_string(),
            format!(
                "Unfavourable: {}h actual vs {}h expected - training or process improvement needed",
                input.actual_hours, expected_hours
            ),
        );
    } else {
        analysis.insert(
            "efficiency".to_string(),
            "Favourable: fewer hours than standard".to_string(),
        );
    }
    if idle_var.is_negative() {
        analysis.insert(
            "idle_time".to_string(),
            format!(
                "Unfavourable: {}h idle time costing {}",
                input.idle_hours,
                idle_var.abs().to_fixed(2)
            ),
        );
    }

    LabourVarianceOutput {
        company_id: input.company_id.clone(),
        department: input.department.clone(),
        period: input.period.clone(),
        rate_variance: rate_var,
        efficiency_variance: eff_var,
        idle_time_variance: idle_var,
        favourable: !total.is_negative(),
        total_variance: total,
        analysis,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentInput {
    pub department: String,
    pub standard_rate: Money,
    pub actual_rate: Money,
    pub standard_hours: Money,
    pub actual_hours: Money,
    pub standard_output: Money,
    pub actual_output: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct DepartmentResult {
    pub department: String,
    #[serde(serialize_with = "two_places")]
    pub rate_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub efficiency_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_cost_variance: Money,
    pub standard_hours: Money,
    pub actual_hours: Money,
    pub standard_rate: Money,
    pub actual_rate: Money,
    pub favorable_rate: bool,
    pub favorable_efficiency: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DepartmentAnalysisOutput {
    pub company_id: String,
    pub period: String,
    #[serde(serialize_with = "two_places")]
    pub total_rate_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_efficiency_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_cost_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_idle_time_variance: Money,
    pub departments: Vec<DepartmentResult>,
}

/// Multi-department analysis, ported from labour-cost-variance-service.
/// Cost convention: rate = (AR - SR) x AH; efficiency flexed to actual output.
pub fn department_labour_analysis(
    company_id: &str,
    period: &str,
    departments: &[DepartmentInput],
) -> DepartmentAnalysisOutput {
    let mut total_rate = Money::zero();
    let mut total_eff = Money::zero();
    let mut results = Vec::with_capacity(departments.len());

    for dept in departments {
        let rate_variance = dept
            .actual_rate
            .minus(&dept.standard_rate)
            .times(&dept.actual_hours);
        let zero = Money::zero();
        let std_hours_for_actual = if dept.actual_output > zero && dept.standard_output > zero {
            dept.standard_hours
                .times(&dept.actual_output)
                .over(&dept.standard_output)
        } else {
            dept.standard_hours.clone()
        };
        let efficiency_variance = dept
            .actual_hours
            .minus(&std_hours_for_actual)
            .times(&dept.standard_rate);

        total_rate = total_rate.plus(&rate_variance);
        total_eff = total_eff.plus(&efficiency_variance);

        results.push(DepartmentResult {
            department: dept.department.clone(),
            total_cost_variance: rate_variance.plus(&efficiency_variance),
            standard_hours: dept.standard_hours.clone(),
            actual_hours: dept.actual_hours.clone(),
            standard_rate: dept.standard_rate.clone(),
            actual_rate: dept.actual_rate.clone(),
            favorable_rate: rate_variance.is_negative(),
            favorable_efficiency: efficiency_variance.is_negative(),
            rate_variance,
            efficiency_variance,
        });
    }

    DepartmentAnalysisOutput {
        company_id: company_id.to_string(),
        period: period.to_string(),
        total_cost_variance: total_rate.plus(&total_eff),
        total_rate_variance: total_rate,
        total_efficiency_variance: total_eff,
        total_idle_time_variance: Money::zero(),
        departments: results,
    }
}

/// [`labour_variance`] as JSON.
pub fn labour_from_json(payload: &Value) -> Result<Value, String> {
    let input: LabourVarianceInput = read(payload)?;
    serde_json::to_value(labour_variance(&input)).map_err(|why| why.to_string())
}

#[derive(Debug, Clone, Deserialize)]
struct Departments {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    departments: Vec<DepartmentInput>,
}

/// [`department_labour_analysis`] as JSON.
pub fn departments_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Departments = read(payload)?;
    let answer = department_labour_analysis(&sent.company_id, &sent.period, &sent.departments);
    serde_json::to_value(answer).map_err(|why| why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn rate_variance_matches_python_service() {
        // python: /calculate-rate-variance?standard_rate=15&actual_rate=16&actual_hours=1000
        // variance = (15 - 16) * 1000 = -1000.0
        assert_eq!(
            labour_rate_variance(&m("15"), &m("16"), &m("1000")),
            m("-1000")
        );
    }

    #[test]
    fn efficiency_variance_uses_expected_hours_when_standard_is_zero() {
        let input = LabourVarianceInput {
            company_id: "c1".into(),
            department: "assembly".into(),
            period: "2026-09".into(),
            standard_rate: m("20"),
            actual_rate: m("20"),
            standard_hours: m("0"),
            actual_hours: m("950"),
            idle_hours: m("10"),
            standard_hours_per_unit: m("2"),
            actual_output: m("500"),
        };
        let out = labour_variance(&input);
        // expected_hours = 500 * 2 = 1000; eff = (1000 - 950) * 20 = 1000
        // idle = -(10 * 20) = -200; total = 0 + 1000 - 200 = 800
        assert_eq!(out.efficiency_variance, m("1000"));
        assert_eq!(out.idle_time_variance, m("-200"));
        assert_eq!(out.total_variance, m("800"));
        assert!(out.favourable);
    }

    #[test]
    fn department_analysis_flexes_standard_hours() {
        let depts = vec![DepartmentInput {
            department: "cutting".into(),
            standard_rate: m("12"),
            actual_rate: m("13"),
            standard_hours: m("400"),
            actual_hours: m("390"),
            standard_output: m("200"),
            actual_output: m("180"),
        }];
        let out = department_labour_analysis("c1", "2026-09", &depts);
        // rate = (13-12)*390 = 390; std_hours_for_actual = (400/200)*180 = 360
        // eff = (390-360)*12 = 360; cost = 750
        assert_eq!(out.departments[0].rate_variance, m("390"));
        assert_eq!(out.departments[0].efficiency_variance, m("360"));
        assert_eq!(out.departments[0].total_cost_variance, m("750"));
        assert!(!out.departments[0].favorable_rate);
        assert!(!out.departments[0].favorable_efficiency);
        assert_eq!(out.total_cost_variance, m("750"));
    }
}

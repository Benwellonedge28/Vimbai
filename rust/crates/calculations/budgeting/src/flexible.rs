#![forbid(unsafe_code)]
//! Flexible budgets, ported from flexible-budget-service
//! (`/calculate`, `/multi-level`, `/variance-analysis`,
//! `/cost-per-unit`, `/prepare-flexed`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::figure;

#[derive(Debug, Clone, Serialize)]
pub struct FlexedBudget {
    #[serde(serialize_with = "two_places")]
    pub budgeted_cost: Money,
    pub budgeted_activity: Money,
    pub actual_activity: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_budget: Money,
    pub budget_formula: String,
}

/// Simple flex (flexible-budget-service `/calculate`). A zero budgeted
/// activity is an `Err` (Python returns an error object).
pub fn flex_budget(
    budgeted_cost: Money,
    budgeted_activity: Money,
    actual_activity: Money,
) -> Result<FlexedBudget, String> {
    if budgeted_activity.is_zero() {
        return Err("Budgeted activity cannot be zero".to_string());
    }
    Ok(FlexedBudget {
        flexed_budget: budgeted_cost
            .times(&actual_activity)
            .over(&budgeted_activity),
        budget_formula: format!(
            "({} / {}) × {}",
            budgeted_cost.to_every_place(),
            budgeted_activity.to_every_place(),
            actual_activity.to_every_place()
        ),
        budgeted_cost,
        budgeted_activity,
        actual_activity,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct FlexMultiLevel {
    #[serde(serialize_with = "two_places")]
    pub budgeted_fixed_cost: Money,
    pub budgeted_variable_rate: Money,
    pub budgeted_activity: Money,
    pub actual_activity: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_fixed_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_variable_cost: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_total_budget: Money,
    #[serde(serialize_with = "two_places")]
    pub original_budget: Money,
    #[serde(serialize_with = "two_places")]
    pub spending_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub activity_variance: Money,
}

/// Fixed + variable flex (flexible-budget-service `/multi-level`).
/// `spending_variance` and `activity_variance` are exact negatives.
pub fn flex_multi_level(
    budgeted_fixed_cost: Money,
    budgeted_variable_rate: Money,
    budgeted_activity: Money,
    actual_activity: Money,
) -> FlexMultiLevel {
    let flexed_variable = budgeted_variable_rate.times(&actual_activity);
    let flexed_total = budgeted_fixed_cost.plus(&flexed_variable);
    let original_total =
        budgeted_fixed_cost.plus(&budgeted_variable_rate.times(&budgeted_activity));
    FlexMultiLevel {
        flexed_fixed_cost: budgeted_fixed_cost.clone(),
        spending_variance: original_total.minus(&flexed_total),
        activity_variance: flexed_total.minus(&original_total),
        budgeted_fixed_cost,
        budgeted_variable_rate,
        budgeted_activity,
        actual_activity,
        flexed_variable_cost: flexed_variable,
        flexed_total_budget: flexed_total,
        original_budget: original_total,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FlexVariance {
    #[serde(serialize_with = "two_places")]
    pub static_budget: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_budget: Money,
    #[serde(serialize_with = "two_places")]
    pub actual_result: Money,
    #[serde(serialize_with = "two_places")]
    pub sales_volume_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub expenditure_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_variance: Money,
    pub interpretation: String,
}

/// The word for a difference: above nothing is good.
fn gain_or_loss(difference: &Money) -> &'static str {
    if difference.is_zero() {
        "None"
    } else if difference.is_negative() {
        "Adverse"
    } else {
        "Favorable"
    }
}

/// Full flexible-budget variance (flexible-budget-service
/// `/variance-analysis`).
pub fn flex_variance_analysis(
    static_budget: Money,
    flexed_budget: Money,
    actual_result: Money,
) -> FlexVariance {
    let total_variance = static_budget.minus(&actual_result);
    FlexVariance {
        sales_volume_variance: flexed_budget.minus(&static_budget),
        expenditure_variance: flexed_budget.minus(&actual_result),
        interpretation: gain_or_loss(&total_variance).to_string(),
        total_variance,
        static_budget,
        flexed_budget,
        actual_result,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FlexedCostPerUnit {
    #[serde(serialize_with = "two_places")]
    pub flexed_budget: Money,
    pub actual_activity: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_cost_per_unit: Money,
}

/// Flexed cost per unit (flexible-budget-service `/cost-per-unit`).
pub fn flexed_cost_per_unit(flexed_budget: Money, actual_activity: Money) -> FlexedCostPerUnit {
    // less than nothing cannot be made, so it has no cost each either
    let flexed_cost_per_unit = flexed_budget.over(&actual_activity.max_zero());
    FlexedCostPerUnit {
        flexed_budget,
        actual_activity,
        flexed_cost_per_unit,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlexReason {
    /// Activity above plan
    Favorable,
    /// Activity below plan
    Unfavorable,
    None,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlexedPrepared {
    #[serde(serialize_with = "two_places")]
    pub original_budget: Money,
    pub original_output: Money,
    pub actual_output: Money,
    #[serde(serialize_with = "two_places")]
    pub flexed_budget: Money,
    #[serde(serialize_with = "two_places")]
    pub volume_variance: Money,
    pub variance_type: String,
}

/// Prepare a flexed budget with a cost/revenue direction flag
/// (flexible-budget-service `/prepare-flexed`).
/// `is_cost=true`: extra output raises the flexed budget (unfavorable);
/// `is_cost=false`: extra revenue output is favorable.
pub fn prepare_flexed(
    original_budget: Money,
    original_output: Money,
    actual_output: Money,
    is_cost: bool,
) -> FlexedPrepared {
    let flexed = original_budget
        .times(&actual_output)
        .over(&original_output.max_zero());
    let volume_variance = flexed.minus(&original_budget);
    let good = if is_cost {
        volume_variance.negate()
    } else {
        volume_variance.clone()
    };
    FlexedPrepared {
        original_budget,
        original_output,
        actual_output,
        flexed_budget: flexed,
        variance_type: gain_or_loss(&good).to_string(),
        volume_variance,
    }
}

/// `flexible-budget-service /calculate`. A zero budgeted activity comes back as a 200 with an
/// `error` key, not a failure, so the adapter reproduces that instead of propagating.
pub fn calculate_from_json(payload: &Value) -> Result<Value, String> {
    match flex_budget(
        figure(payload, "budgeted_cost")?,
        figure(payload, "budgeted_activity")?,
        figure(payload, "actual_activity")?,
    ) {
        Ok(result) => {
            serde_json::to_value(result).map_err(|error| format!("could not serialise: {error}"))
        }
        Err(message) => Ok(serde_json::json!({ "error": message })),
    }
}

/// `flexible-budget-service /multi-level`. Arguments arrive as query parameters and are merged into
/// the payload by the API layer.
pub fn multi_level_from_json(payload: &Value) -> Result<Value, String> {
    serde_json::to_value(flex_multi_level(
        figure(payload, "budgeted_fixed_cost")?,
        figure(payload, "budgeted_variable_rate")?,
        figure(payload, "budgeted_activity")?,
        figure(payload, "actual_activity")?,
    ))
    .map_err(|error| format!("could not serialise: {error}"))
}

/// `flexible-budget-service /variance-analysis`.
pub fn variance_from_json(payload: &Value) -> Result<Value, String> {
    serde_json::to_value(flex_variance_analysis(
        figure(payload, "static_budget")?,
        figure(payload, "flexed_budget")?,
        figure(payload, "actual_result")?,
    ))
    .map_err(|error| format!("could not serialise: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn simple_flex() {
        let f = flex_budget(m("10000"), m("1000"), m("1200")).unwrap();
        assert_eq!(f.flexed_budget, m("12000"));
        assert!(f.budget_formula.contains("10000"));
        assert!(flex_budget(m("1000"), m("0"), m("100")).is_err());
    }

    #[test]
    fn multi_level_flex() {
        let flexed = flex_multi_level(m("5000"), m("4"), m("1000"), m("1200"));
        assert_eq!(flexed.flexed_fixed_cost, m("5000"));
        assert_eq!(flexed.flexed_variable_cost, m("4800"));
        assert_eq!(flexed.flexed_total_budget, m("9800"));
        assert_eq!(flexed.original_budget, m("9000"));
        assert_eq!(flexed.spending_variance, m("-800"));
        assert_eq!(flexed.activity_variance, m("800"));
    }

    #[test]
    fn variance_directions() {
        let v = flex_variance_analysis(m("9000"), m("9800"), m("9500"));
        assert_eq!(v.sales_volume_variance, m("800"));
        assert_eq!(v.expenditure_variance, m("300"));
        assert_eq!(v.total_variance, m("-500"));
        assert_eq!(v.interpretation, "Adverse");
        assert_eq!(
            flex_variance_analysis(m("100"), m("100"), m("90")).interpretation,
            "Favorable"
        );
        assert_eq!(
            flex_variance_analysis(m("100"), m("100"), m("100")).interpretation,
            "None"
        );
    }

    #[test]
    fn cost_per_unit_guard() {
        assert_eq!(
            flexed_cost_per_unit(m("9800"), m("1200"))
                .flexed_cost_per_unit
                .round(2),
            m("8.17")
        );
        assert_eq!(
            flexed_cost_per_unit(m("9800"), m("0")).flexed_cost_per_unit,
            m("0")
        );
    }

    #[test]
    fn prepared_flexed_directions() {
        // Cost: higher output -> unfavorable
        let c = prepare_flexed(m("10000"), m("1000"), m("1200"), true);
        assert_eq!(c.flexed_budget, m("12000"));
        assert_eq!(c.variance_type, "Adverse");
        // Revenue: higher output -> favorable
        let r = prepare_flexed(m("10000"), m("1000"), m("1200"), false);
        assert_eq!(r.variance_type, "Favorable");
        // No movement
        assert_eq!(
            prepare_flexed(m("10000"), m("1000"), m("1000"), true).variance_type,
            "None"
        );
        // Zero denominator
        let z = prepare_flexed(m("10000"), m("0"), m("500"), true);
        assert_eq!(z.flexed_budget, m("0"));
        assert_eq!(z.volume_variance, m("-10000"));
        assert_eq!(z.variance_type, "Favorable");
    }

    #[test]
    fn a_figure_nobody_sent_is_refused_by_name() {
        let asked = serde_json::json!({"static_budget": "100", "flexed_budget": "90"});
        let why = variance_from_json(&asked).unwrap_err();
        assert!(why.starts_with("actual_result"), "{why}");
    }
}

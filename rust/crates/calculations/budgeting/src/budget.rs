#![forbid(unsafe_code)]
//! Core budgeting: prepare / monitor / variance / forecast,
//! ported from budget-service with exact formula parity.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{hundredths, percent_of};

#[derive(Debug, Clone, Serialize)]
pub struct PrepareResult {
    pub company_id: String,
    #[serde(serialize_with = "two_places")]
    pub revenue: Money,
    #[serde(serialize_with = "two_places")]
    pub cogs: Money,
    #[serde(serialize_with = "two_places")]
    pub gross_profit: Money,
    #[serde(serialize_with = "two_places")]
    pub opex: Money,
    #[serde(serialize_with = "two_places")]
    pub ebitda: Money,
}

/// High-level budget summary (budget-service `/prepare`).
pub fn prepare_budget(company_id: &str, revenue: Money, cogs: Money, opex: Money) -> PrepareResult {
    let gross_profit = revenue.minus(&cogs);
    PrepareResult {
        company_id: company_id.to_string(),
        ebitda: gross_profit.minus(&opex),
        revenue,
        cogs,
        gross_profit,
        opex,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MonitorResult {
    pub company_id: String,
    #[serde(serialize_with = "two_places")]
    pub budget: Money,
    #[serde(serialize_with = "two_places")]
    pub actual: Money,
    #[serde(serialize_with = "two_places")]
    pub variance: Money,
    #[serde(serialize_with = "two_places")]
    pub variance_pct: Money,
    pub status: String,
}

/// Single budget line monitor (budget-service `/monitor`).
/// `on_track` when |pct| < 5, else `attention_needed`.
pub fn monitor_budget(company_id: &str, budget: Money, actual: Money) -> MonitorResult {
    let variance = actual.minus(&budget);
    let variance_pct = percent_of(&variance, &budget);
    let on_track = variance_pct.abs() < Money::from_i64(5);
    MonitorResult {
        company_id: company_id.to_string(),
        budget,
        actual,
        variance,
        variance_pct,
        status: if on_track {
            "on_track".to_string()
        } else {
            "attention_needed".to_string()
        },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetItem {
    pub item_id: String,
    pub item_name: String,
    pub category: String,
    pub budget: Money,
    pub actual: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct VarianceItemAnalysis {
    pub item_id: String,
    pub item_name: String,
    pub category: String,
    #[serde(serialize_with = "two_places")]
    pub budget: Money,
    #[serde(serialize_with = "two_places")]
    pub actual: Money,
    #[serde(serialize_with = "two_places")]
    pub variance: Money,
    #[serde(serialize_with = "two_places")]
    pub variance_pct: Money,
    /// favorable = under budget (variance < 0)
    pub favorable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SignificantVariance {
    pub item: String,
    #[serde(serialize_with = "two_places")]
    pub variance: Money,
    #[serde(serialize_with = "two_places")]
    pub variance_pct: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct VarianceSummary {
    #[serde(serialize_with = "two_places")]
    pub total_budget: Money,
    #[serde(serialize_with = "two_places")]
    pub total_actual: Money,
    #[serde(serialize_with = "two_places")]
    pub total_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub variance_pct: Money,
    pub cost_center: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetVarianceRequest {
    pub company_id: String,
    pub period: String,
    pub items: Vec<BudgetItem>,
    #[serde(default)]
    pub cost_center: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BudgetVarianceResult {
    pub summary: VarianceSummary,
    pub item_analysis: Vec<VarianceItemAnalysis>,
    /// Items whose |variance_pct| exceeds 10%.
    pub significant_variances: Vec<SignificantVariance>,
    pub recommendations: Vec<String>,
}

/// Item-level variance analysis (budget-service `/analyze`).
pub fn analyze_budget_variance(req: &BudgetVarianceRequest) -> BudgetVarianceResult {
    let mut item_analysis = Vec::with_capacity(req.items.len());
    let mut significant = Vec::new();
    for item in &req.items {
        let variance = item.actual.minus(&item.budget);
        let variance_pct = percent_of(&variance, &item.budget);
        if variance_pct.abs() > Money::from_i64(10) {
            significant.push(SignificantVariance {
                item: item.item_name.clone(),
                variance: variance.clone(),
                variance_pct: variance_pct.clone(),
            });
        }
        item_analysis.push(VarianceItemAnalysis {
            item_id: item.item_id.clone(),
            item_name: item.item_name.clone(),
            category: item.category.clone(),
            budget: item.budget.clone(),
            actual: item.actual.clone(),
            favorable: variance.is_negative(),
            variance,
            variance_pct,
        });
    }
    let total_budget = Money::sum(req.items.iter().map(|item| &item.budget));
    let total_actual = Money::sum(req.items.iter().map(|item| &item.actual));
    let total_variance = total_actual.minus(&total_budget);
    let total_variance_pct = percent_of(&total_variance, &total_budget);
    let mut recommendations = Vec::new();
    if total_variance_pct.abs() > Money::from_i64(5) {
        recommendations
            .push("Overall budget variance exceeds 5% — investigate drivers".to_string());
    }
    if significant.len() > 5 {
        recommendations.push("Multiple significant variances — review exception items".to_string());
    }
    BudgetVarianceResult {
        summary: VarianceSummary {
            total_budget,
            total_actual,
            total_variance,
            variance_pct: total_variance_pct,
            cost_center: req.cost_center.clone(),
        },
        item_analysis,
        significant_variances: significant,
        recommendations,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActualResult {
    pub account_id: Option<String>,
    pub description: String,
    pub budget: Money,
    pub actual: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct OutsideTolerance {
    pub account_id: Option<String>,
    pub description: String,
    #[serde(serialize_with = "two_places")]
    pub budget: Money,
    #[serde(serialize_with = "two_places")]
    pub actual: Money,
    #[serde(serialize_with = "two_places")]
    pub variance: Money,
    #[serde(serialize_with = "two_places")]
    pub variance_pct: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetailedVarianceResult {
    pub company_id: String,
    pub budget_id: String,
    #[serde(serialize_with = "two_places")]
    pub total_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub favorable_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub unfavorable_variance: Money,
    pub items_outside_tolerance: Vec<OutsideTolerance>,
    pub corrective_actions: Vec<String>,
}

/// Favorable/unfavorable split (budget-service `/variance-analysis`).
/// Favorable accumulates absolute under-spend; unfavorable accumulates
/// over-spend. `total_variance = unfavorable - favorable`.
pub fn detailed_variance_analysis(
    company_id: &str,
    budget_id: &str,
    actual_results: &[ActualResult],
    tolerance_percentage: &Money,
) -> DetailedVarianceResult {
    let mut favorable = Money::zero();
    let mut unfavorable = Money::zero();
    let mut outside = Vec::new();
    for item in actual_results {
        let variance = item.actual.minus(&item.budget);
        if variance.is_negative() {
            favorable = favorable.plus(&variance.abs());
        } else {
            unfavorable = unfavorable.plus(&variance);
        }
        let variance_pct = percent_of(&variance, &item.budget);
        if variance_pct.abs() > *tolerance_percentage {
            outside.push(OutsideTolerance {
                account_id: item.account_id.clone(),
                description: item.description.clone(),
                budget: item.budget.clone(),
                actual: item.actual.clone(),
                variance,
                variance_pct,
            });
        }
    }
    DetailedVarianceResult {
        company_id: company_id.to_string(),
        budget_id: budget_id.to_string(),
        total_variance: unfavorable.minus(&favorable),
        favorable_variance: favorable,
        unfavorable_variance: unfavorable,
        items_outside_tolerance: outside,
        corrective_actions: vec![
            "Review pricing strategy".to_string(),
            "Renegotiate supplier contracts".to_string(),
            "Implement cost controls".to_string(),
        ],
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastRequest {
    pub company_id: String,
    pub periods: i64,
    #[serde(default = "default_method")]
    pub forecast_method: String,
    pub historical_data: Vec<Money>,
    #[serde(default)]
    pub growth_rates: BTreeMap<String, Money>,
    #[serde(default)]
    pub seasonal_factors: BTreeMap<String, Money>,
}

fn default_method() -> String {
    "growth_rate".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct Projection {
    pub period: i64,
    #[serde(serialize_with = "two_places")]
    pub projected_value: Money,
    pub growth_rate: Money,
    pub seasonal_factor: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConfidenceInterval {
    pub period: i64,
    #[serde(serialize_with = "two_places")]
    pub lower: Money,
    #[serde(serialize_with = "two_places")]
    pub upper: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct ForecastResult {
    pub company_id: String,
    pub forecast_method: String,
    pub periods_forecast: i64,
    pub projections: Vec<Projection>,
    pub confidence_intervals: Vec<ConfidenceInterval>,
    pub accuracy_score: Money,
}

/// Growth-rate forecast (budget-service `/forecast`). Default growth
/// 3%; quarters `Q1..Q4` selected by `(i-1)//3 + 1`; default factor 1.0;
/// confidence band ±10%.
pub fn generate_forecast(req: &ForecastRequest) -> ForecastResult {
    let base_value = Money::sum(&req.historical_data);
    let growth = req.growth_rates.get("default").cloned();
    let growth = growth.unwrap_or_else(|| hundredths(3));
    let one_more = Money::from_i64(1).plus(&growth);
    let mut projections = Vec::new();
    let mut intervals = Vec::new();
    for i in 1..=req.periods {
        let quarter = (i - 1) / 3 + 1;
        let seasonal = req.seasonal_factors.get(&format!("Q{quarter}")).cloned();
        let seasonal = seasonal.unwrap_or_else(|| Money::from_i64(1));
        let projected = base_value
            .times(&one_more.pow(i as u32))
            .times(&seasonal)
            .round(2);
        intervals.push(ConfidenceInterval {
            period: i,
            lower: projected.times(&hundredths(90)),
            upper: projected.times(&hundredths(110)),
        });
        projections.push(Projection {
            period: i,
            projected_value: projected,
            growth_rate: growth.clone(),
            seasonal_factor: seasonal,
        });
    }
    ForecastResult {
        company_id: req.company_id.clone(),
        forecast_method: req.forecast_method.clone(),
        periods_forecast: req.periods,
        projections,
        confidence_intervals: intervals,
        accuracy_score: hundredths(92),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScenarioRow {
    pub period: i64,
    #[serde(serialize_with = "two_places")]
    pub revenue: Money,
    #[serde(serialize_with = "two_places")]
    pub expenses: Money,
    #[serde(serialize_with = "two_places")]
    pub profit: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct RollingForecastResult {
    pub company_id: String,
    #[serde(serialize_with = "two_places")]
    pub base_actual: Money,
    pub forward_projections: Vec<ScenarioRow>,
    pub optimistic: Vec<ScenarioRow>,
    pub pessimistic: Vec<ScenarioRow>,
    pub recommended_scenario: String,
}

/// Rolling forecast (budget-service `/rolling-forecast`). The Python
/// body is a fixed base-1M model with 5%/3%/7% growth — ported
/// verbatim, including its independence from `base_periods`.
pub fn rolling_forecast(company_id: &str, forward_periods: i64) -> RollingForecastResult {
    let grown = |base: i64, rate: i64, periods: i64| {
        Money::from_i64(base)
            .times(&hundredths(rate).pow(periods as u32))
            .round(2)
    };
    let forward: Vec<ScenarioRow> = (1..=forward_periods)
        .map(|i| ScenarioRow {
            period: i,
            revenue: grown(1_000_000, 105, i),
            expenses: grown(700_000, 103, i),
            profit: grown(300_000, 107, i),
        })
        .collect();
    let changed = |revenue: i64, expenses: i64| -> Vec<ScenarioRow> {
        let rows = forward.iter().map(|row| {
            let revenue = row.revenue.times(&hundredths(revenue));
            let expenses = row.expenses.times(&hundredths(expenses));
            ScenarioRow {
                period: row.period,
                profit: revenue.minus(&expenses),
                revenue,
                expenses,
            }
        });
        rows.collect()
    };
    let optimistic = changed(110, 95);
    let pessimistic = changed(90, 105);
    RollingForecastResult {
        company_id: company_id.to_string(),
        base_actual: Money::from_i64(1_000_000),
        forward_projections: forward,
        optimistic,
        pessimistic,
        recommended_scenario: "base".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn prepare_and_monitor() {
        let p = prepare_budget("c1", m("1000000"), m("600000"), m("250000"));
        assert_eq!(p.gross_profit, m("400000"));
        assert_eq!(p.ebitda, m("150000"));
        let near = monitor_budget("c1", m("1000"), m("1040"));
        assert_eq!(near.variance, m("40"));
        assert_eq!(near.variance_pct, m("4"));
        assert_eq!(near.status, "on_track");
        let m2 = monitor_budget("c1", m("1000"), m("1060"));
        assert_eq!(m2.status, "attention_needed");
        assert_eq!(monitor_budget("c1", m("0"), m("50")).variance_pct, m("0"));
    }

    #[test]
    fn variance_analysis_flags_and_recommends() {
        let req = BudgetVarianceRequest {
            company_id: "c1".into(),
            period: "2026-09".into(),
            cost_center: "ops".into(),
            items: vec![
                BudgetItem {
                    item_id: "1".into(),
                    item_name: "Rent".into(),
                    category: "fixed".into(),
                    budget: m("1000"),
                    actual: m("1150"),
                },
                BudgetItem {
                    item_id: "2".into(),
                    item_name: "Power".into(),
                    category: "variable".into(),
                    budget: m("1000"),
                    actual: m("950"),
                },
            ],
        };
        let r = analyze_budget_variance(&req);
        assert_eq!(r.summary.total_budget, m("2000"));
        assert_eq!(r.summary.total_actual, m("2100"));
        assert_eq!(r.summary.total_variance, m("100"));
        assert_eq!(r.summary.variance_pct, m("5"));
        // 15% over -> flagged; 5% under -> not
        assert_eq!(r.significant_variances.len(), 1);
        assert_eq!(r.significant_variances[0].item, "Rent");
        assert!(!r.item_analysis[0].favorable);
        assert!(r.item_analysis[1].favorable);
        // exactly 5% is not > 5 -> no recommendation
        assert!(r.recommendations.is_empty());
    }

    #[test]
    fn detailed_variance_split() {
        let res = vec![
            ActualResult {
                account_id: Some("a1".into()),
                description: "sales".into(),
                budget: m("1000"),
                actual: m("900"),
            },
            ActualResult {
                account_id: Some("a2".into()),
                description: "costs".into(),
                budget: m("500"),
                actual: m("560"),
            },
        ];
        let r = detailed_variance_analysis("c1", "b1", &res, &m("5"));
        assert_eq!(r.favorable_variance, m("100"));
        assert_eq!(r.unfavorable_variance, m("60"));
        assert_eq!(r.total_variance, m("-40"));
        assert_eq!(r.items_outside_tolerance.len(), 2);
        assert_eq!(r.corrective_actions.len(), 3);
    }

    #[test]
    fn forecast_with_seasonality() {
        let mut seasons = BTreeMap::new();
        seasons.insert("Q2".to_string(), m("1.2"));
        let req = ForecastRequest {
            company_id: "c1".into(),
            periods: 4,
            forecast_method: "growth_rate".into(),
            historical_data: vec![m("100"), m("200")],
            growth_rates: BTreeMap::new(),
            seasonal_factors: seasons,
        };
        let f = generate_forecast(&req);
        assert_eq!(f.projections.len(), 4);
        // period 1: 300 * 1.03^1 * 1.0 = 309
        assert_eq!(f.projections[0].projected_value, m("309"));
        // period 4: Q2 -> 300 * 1.03^4 * 1.2
        assert_eq!(f.projections[3].projected_value, m("405.18"));
        assert_eq!(f.projections[3].seasonal_factor, m("1.2"));
        assert_eq!(f.confidence_intervals[0].upper, m("339.9"));
        assert_eq!(f.accuracy_score, m("0.92"));
    }

    #[test]
    fn rolling_forecast_scenarios() {
        let r = rolling_forecast("c1", 2);
        assert_eq!(r.forward_projections.len(), 2);
        assert_eq!(r.optimistic[0].revenue, m("1155000"));
        assert_eq!(r.pessimistic[0].revenue, m("945000"));
        assert_eq!(r.recommended_scenario, "base");
    }
}

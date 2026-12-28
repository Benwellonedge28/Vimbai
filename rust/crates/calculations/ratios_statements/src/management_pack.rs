//! How far a company is from its targets, and what its next five years look like if they go as it says.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{
    as_sent, from_zero_to, hundredths, not_below_zero, read, text, Lines,
};
use vimbai_common::Money;

use crate::{over, share, shown};

#[derive(Debug, Clone, Deserialize)]
struct Metric {
    metric_name: String,
    current_value: Money,
    #[serde(default)]
    target_value: Option<Money>,
    #[serde(default)]
    trend: String,
}

#[derive(Debug, Clone, Deserialize)]
struct DashboardRequest {
    #[serde(default)]
    company_id: Value,
    #[serde(default)]
    dashboard_date: Value,
    metrics: Vec<Metric>,
}

/// Each figure beside its target, the best first, with a warning for those below it.
///
/// - from 100% of the target it is above, from 90% on it, and below that it is below. This is decided before rounding, and
///   figures of the same height stay in the order they were sent;
/// - a figure without a target, or with one of zero or less, has no share of it. It is `No Target` and does not count in the health;
/// - the health is the part of those with a target that are on it or above.
///
/// Until 2026-12-26 one without a target was 100% below it, and a figure that could not be read was zero.
pub fn dashboard_from_json(payload: &Value) -> Result<Value, String> {
    let request: DashboardRequest = read(payload)?;
    let (mut on, mut above, mut below) = (0u32, 0u32, 0u32);
    let mut alerts = Vec::new();
    let mut lines: Vec<(Option<Money>, Value)> = Vec::with_capacity(request.metrics.len());
    let hundred = Money::from_i64(100);
    for metric in &request.metrics {
        let current = &metric.current_value;
        let target = metric.target_value.as_ref();
        let reached = share(Some(current), target);
        let status = match &reached {
            None => "No Target",
            Some(part) if *part >= hundred => {
                above += 1;
                "Above Target"
            }
            Some(part) if *part >= Money::from_i64(90) => {
                on += 1;
                "On Target"
            }
            Some(part) => {
                below += 1;
                let short = hundred.minus(part).to_fixed(1);
                alerts.push(format!("{} is {short}% below target", metric.metric_name));
                "Below Target"
            }
        };
        let line = json!({
            "metric": metric.metric_name,
            "current": as_sent(current),
            "target": target.map(as_sent),
            "variance": target.map(|target| as_sent(&current.minus(target))),
            "pct_of_target": shown(reached.clone(), 2),
            "trend": metric.trend,
            "status": status,
        });
        lines.push((reached, line));
    }
    lines.sort_by(|a, b| b.0.cmp(&a.0));
    let top: Vec<&Value> = lines
        .iter()
        .filter(|(reached, _)| reached.is_some())
        .take(3)
        .map(|(_, line)| &line["metric"])
        .collect();
    let count = |of: u32| Money::from_u64(u64::from(of));
    let health = share(Some(&count(on + above)), Some(&count(on + above + below)));
    Ok(json!({
        "company_id": request.company_id,
        "dashboard_date": request.dashboard_date,
        "kpi_summary": {
            "total_metrics": lines.len(),
            "on_target": on,
            "above_target": above,
            "below_target": below,
            "health_score": shown(health, 2),
        },
        "alerts": alerts,
        "top_performers": top,
        "metric_analysis": lines.iter().map(|(_, line)| line).collect::<Vec<_>>(),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct PlanRequest {
    #[serde(default)]
    company_id: Value,
    #[serde(default)]
    fiscal_year: Value,
    #[serde(default)]
    historical_data: Map<String, Value>,
    #[serde(default)]
    growth_assumptions: Map<String, Value>,
}

/// The years a plan looks ahead.
const YEARS: u32 = 5;

/// A plan of five years.
///
/// - the revenue of the last year grows by `revenue_growth` every year, from the first year on;
/// - the costs, what is bought to last, and the working capital are parts of the revenue: `cost_ratio`,
///   `capital_expenditure_ratio` and `working_capital_ratio`. One that was not sent is the part it was last year, when
///   `costs`, `capital_expenditure` or `working_capital` was sent beside the revenue;
/// - `debt_ratio` is the part that is borrowed, and the owners bring the rest;
/// - the two tests take a tenth off the revenue and put a twentieth on the costs, unless the caller sends `revenue_fall` and
///   `cost_rise`. They are in the answer;
/// - what was not sent is in `missing_figures`, and every line that needs it is null.
///
/// Until 2026-12-26 a company without any figures was given a revenue of 10,000,000 that grew by a tenth, and for every company
/// the costs were 70% of the revenue, the purchases 10%, the working capital 15% and the debts 40%.
pub fn plan_from_json(payload: &Value) -> Result<Value, String> {
    let request: PlanRequest = read(payload)?;
    let mut last = Lines::of(&request.historical_data);
    let mut assumed = Lines::of(&request.growth_assumptions);
    let base = last.need("revenue")?;
    let growth = assumed.need("revenue_growth")?;
    if let Some(base) = &base {
        not_below_zero(base, "revenue")?;
    }
    if growth.as_ref().is_some_and(|g| *g < Money::from_i64(-1)) {
        return Err(
            "revenue_growth cannot be below -1: a revenue cannot fall by more than all of it"
                .to_string(),
        );
    }
    let one = Money::from_i64(1);
    let revenue: Option<Vec<Money>> = base.as_ref().zip(growth.as_ref()).map(|(base, growth)| {
        (1..=YEARS)
            .map(|year| base.times(&one.plus(growth).pow(year)))
            .collect()
    });

    let mut part = |ratio: &str, amount: &str| -> Result<Option<Money>, String> {
        let part = match assumed.read(ratio)? {
            Some(part) => Some(part),
            None => over(last.read(amount)?.as_ref(), base.as_ref()),
        };
        match &part {
            Some(part) => not_below_zero(part, ratio)?,
            None => assumed.missing.push(ratio.to_string()),
        }
        Ok(part)
    };
    let costs = part("cost_ratio", "costs")?;
    let bought = part("capital_expenditure_ratio", "capital_expenditure")?;
    let working = part("working_capital_ratio", "working_capital")?;
    let debt = assumed.need("debt_ratio")?;
    if let Some(debt) = &debt {
        from_zero_to(debt, 1, "debt_ratio")?;
    }
    let fall = assumed
        .read("revenue_fall")?
        .unwrap_or_else(|| hundredths(10));
    from_zero_to(&fall, 1, "revenue_fall")?;
    let rise = assumed.read("cost_rise")?.unwrap_or_else(|| hundredths(5));
    not_below_zero(&rise, "cost_rise")?;

    let of = |part: Option<&Money>| -> Option<Vec<Value>> {
        let (years, part) = (revenue.as_ref()?, part?);
        Some(
            years
                .iter()
                .map(|year| text(&year.times(part), 2))
                .collect(),
        )
    };
    let dearer = costs.as_ref().map(|costs| costs.times(&one.plus(&rise)));
    let mut missing = last.missing;
    missing.extend(assumed.missing);
    Ok(json!({
        "company_id": request.company_id,
        "fiscal_year": request.fiscal_year,
        "financial_plan": {
            "company_id": request.company_id,
            "planning_period": request.fiscal_year,
            "revenue_projections": of(Some(&one)),
            "cost_projections": of(costs.as_ref()),
            "capital_expenditure_plan": of(bought.as_ref()),
            "working_capital_requirements": of(working.as_ref()),
            "financing_plan": {
                "debt_ratio": shown(debt.clone(), 4),
                "equity_ratio": shown(debt.map(|debt| one.minus(&debt)), 4),
            },
        },
        "key_assumptions": request.growth_assumptions,
        "sensitivity_analysis": {
            "revenue_fall": text(&fall, 4),
            "cost_rise": text(&rise, 4),
            "revenue_growth": of(Some(&one.minus(&fall))),
            "cost_increase": of(dearer.as_ref()),
        },
        "missing_figures": missing,
        "recommendations": [
            "Monitor revenue growth assumptions quarterly",
            "Review cost structure annually",
            "Maintain capital reserve for contingencies",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_beside_their_targets() {
        let out = dashboard_from_json(&json!({
            "company_id": "c-1", "dashboard_date": "2026-12-26",
            "metrics": [
                { "metric_name": "Tickets", "current_value": 70, "target_value": 100 },
                { "metric_name": "A", "current_value": 90, "target_value": 100, "trend": "flat" },
                { "metric_name": "B", "current_value": 100, "target_value": 100 },
                { "metric_name": "C", "current_value": 50, "target_value": 50 },
                { "metric_name": "Headcount", "current_value": 12, "target_value": 0 },
                { "metric_name": "Visits", "current_value": 12 }
            ]
        }))
        .unwrap();
        assert_eq!(
            out["kpi_summary"],
            json!({ "total_metrics": 6, "on_target": 1, "above_target": 2, "below_target": 1, "health_score": "75.00" })
        );
        assert_eq!(out["top_performers"], json!(["B", "C", "A"]));
        assert_eq!(out["alerts"], json!(["Tickets is 30.0% below target"]));
        assert_eq!(
            out["metric_analysis"][3],
            json!({ "metric": "Tickets", "current": "70.00", "target": "100.00", "variance": "-30.00",
                    "pct_of_target": "70.00", "trend": "", "status": "Below Target" })
        );
        assert_eq!(out["metric_analysis"][4]["status"], "No Target");
        assert!(out["metric_analysis"][5]["pct_of_target"].is_null());
    }

    #[test]
    fn a_target_is_met_by_the_figure_and_not_by_what_is_shown() {
        let nearly = json!({ "metrics": [{ "metric_name": "A", "current_value": "99.999", "target_value": 100 }] });
        let out = dashboard_from_json(&nearly).unwrap();
        assert_eq!(out["metric_analysis"][0]["pct_of_target"], "100.00");
        assert_eq!(out["metric_analysis"][0]["status"], "On Target");
        assert!(dashboard_from_json(&json!({}))
            .unwrap_err()
            .contains("metrics"));
        let unread = json!({ "metrics": [{ "metric_name": "A", "current_value": "many" }] });
        assert!(dashboard_from_json(&unread).is_err());
    }

    #[test]
    fn a_plan_grows_from_what_the_company_sent() {
        let out = plan_from_json(&json!({
            "company_id": "c-1", "fiscal_year": "2026",
            "historical_data": { "revenue": 100, "costs": 60, "working_capital": 20 },
            "growth_assumptions": { "revenue_growth": 0.5, "cost_ratio": 0.5, "capital_expenditure_ratio": 0.1,
                                    "debt_ratio": 0.4 }
        }))
        .unwrap();
        let plan = &out["financial_plan"];
        assert_eq!(
            plan["revenue_projections"],
            json!(["150.00", "225.00", "337.50", "506.25", "759.38"])
        );
        // half, as it was asked, and not the 60% of last year
        assert_eq!(plan["cost_projections"][0], "75.00");
        assert_eq!(plan["capital_expenditure_plan"][0], "15.00");
        // the fifth it was last year
        assert_eq!(plan["working_capital_requirements"][0], "30.00");
        assert_eq!(
            plan["financing_plan"],
            json!({ "debt_ratio": "0.4000", "equity_ratio": "0.6000" })
        );
        assert_eq!(out["sensitivity_analysis"]["revenue_growth"][0], "135.00");
        assert_eq!(out["sensitivity_analysis"]["cost_increase"][0], "78.75");
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn a_plan_without_figures_makes_none_up() {
        let out = plan_from_json(&json!({ "company_id": "c-1", "fiscal_year": "2026" })).unwrap();
        assert_eq!(
            out["missing_figures"],
            json!([
                "revenue",
                "revenue_growth",
                "cost_ratio",
                "capital_expenditure_ratio",
                "working_capital_ratio",
                "debt_ratio"
            ])
        );
        let plan = &out["financial_plan"];
        for line in [
            "revenue_projections",
            "cost_projections",
            "capital_expenditure_plan",
            "working_capital_requirements",
        ] {
            assert!(plan[line].is_null(), "{line}");
        }
        assert!(out["sensitivity_analysis"]["cost_increase"].is_null());
        let some = json!({ "historical_data": { "revenue": 0 }, "growth_assumptions": { "revenue_growth": 0.1 } });
        let out = plan_from_json(&some).unwrap();
        assert_eq!(out["financial_plan"]["revenue_projections"][4], "0.00");
        assert!(out["financial_plan"]["cost_projections"].is_null());
    }

    #[test]
    fn a_plan_that_cannot_be_right_is_refused() {
        let plan = |history: Value, assumed: Value| {
            plan_from_json(&json!({ "historical_data": history, "growth_assumptions": assumed }))
        };
        assert!(plan(json!({ "revenue": -1 }), json!({})).is_err());
        assert!(plan(json!({ "revenue": "lots" }), json!({})).is_err());
        assert!(plan(json!({}), json!({ "revenue_growth": -2 })).is_err());
        assert!(plan(json!({}), json!({ "debt_ratio": 40 })).is_err());
        assert!(plan(json!({}), json!({ "cost_ratio": -1 })).is_err());
    }
}

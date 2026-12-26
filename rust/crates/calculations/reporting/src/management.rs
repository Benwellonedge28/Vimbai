//! The pack for the managers: every line against its budget, and the figures at the top.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::{percent, read, text_or_null};
use vimbai_common::figures::Lines;

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    report_date: Option<String>,
    #[serde(default)]
    period: String,
    #[serde(default)]
    actuals: Map<String, Value>,
    #[serde(default)]
    budget: Map<String, Value>,
    /// The lines that are costs, where less is better.
    #[serde(default)]
    cost_lines: Option<Vec<String>>,
    /// The revenue that was expected, for how good that was.
    #[serde(default)]
    revenue_forecast: Option<Money>,
}

impl Request {
    /// Without `cost_lines`: `cogs`, `opex`, and every name with cost or expense in it.
    fn is_cost(&self, name: &str) -> bool {
        match &self.cost_lines {
            Some(names) => names.iter().any(|one| one == name),
            None => {
                let name = name.to_lowercase();
                ["cogs", "opex"].contains(&name.as_str())
                    || name.contains("cost")
                    || name.contains("expense")
            }
        }
    }
}

/// How far an amount is from the one that was planned, in hundredths of that.
fn off_by(actual: Option<&Money>, planned: Option<&Money>) -> Option<Money> {
    let (actual, planned) = actual.zip(planned)?;
    percent(&actual.minus(planned), &planned.abs())
}

/// The pack, with the lines in the order they were sent.
///
/// - more than the budget is good for income and bad for a cost;
/// - a line without a budget has no variance. A figure that needs a line that was not sent is null;
/// - `forecast_accuracy` is 100 less how far the revenue is from `revenue_forecast`, in hundredths of the revenue.
///
/// Until 2026-12-26 a cost above its budget was favourable, a missing budget was one dollar for the figures at the top, and
/// every forecast was 92.5% right.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let (actuals, budget) = (Lines::of(&request.actuals), Lines::of(&request.budget));
    let mut lines = Vec::new();
    let mut bad = 0;
    for name in request.actuals.keys() {
        let (actual, planned) = (actuals.read(name)?, budget.read(name)?);
        let change = actual
            .as_ref()
            .zip(planned.as_ref())
            .map(|(now, plan)| now.minus(plan));
        let part = off_by(actual.as_ref(), planned.as_ref());
        let status = match &change {
            None => "No budget",
            Some(change) if change.is_zero() => "On budget",
            Some(change) if change.is_negative() == request.is_cost(name) => "Favorable",
            Some(_) => {
                bad += usize::from(
                    part.as_ref()
                        .is_none_or(|part| part.abs() > Money::from_i64(5)),
                );
                "Unfavorable"
            }
        };
        lines.push(json!({
            "line_item": name,
            "actual": text_or_null(actual.as_ref(), 2),
            "budget": text_or_null(planned.as_ref(), 2),
            "variance": text_or_null(change.as_ref(), 2),
            "variance_pct": text_or_null(part.as_ref(), 2),
            "status": status,
        }));
    }

    let both = |lines: &Lines| -> Result<Option<Money>, String> {
        Ok(lines
            .read("cogs")?
            .zip(lines.read("opex")?)
            .map(|(goods, rest)| goods.plus(&rest)))
    };
    let (revenue, costs) = (actuals.read("revenue")?, both(&actuals)?);
    let less = |costs: Option<&Money>| {
        revenue
            .as_ref()
            .zip(costs)
            .map(|(revenue, costs)| revenue.minus(costs))
    };
    let of_revenue = |part: Option<&Money>| {
        part.zip(revenue.as_ref())
            .and_then(|(part, revenue)| percent(part, revenue))
    };
    let gross = less(actuals.read("cogs")?.as_ref());
    let hundred = Money::from_i64(100);
    let accuracy = off_by(request.revenue_forecast.as_ref(), revenue.as_ref())
        .map(|off| hundred.minus(&off.abs()).max_zero());
    let more = off_by(revenue.as_ref(), budget.read("revenue")?.as_ref());
    let costlier = off_by(costs.as_ref(), both(&budget)?.as_ref());
    let recommendations: Vec<String> = (bad > 0)
        .then(|| format!("{bad} items significantly worse than budget - review drivers"))
        .into_iter()
        .collect();
    Ok(json!({
        "company_id": request.company_id,
        "report_date": request.report_date,
        "period": request.period,
        "variance_analysis": lines,
        "performance_summary": {
            "total_revenue": text_or_null(revenue.as_ref(), 2),
            "total_costs": text_or_null(costs.as_ref(), 2),
            "gross_margin": text_or_null(of_revenue(gross.as_ref()).as_ref(), 2),
            "ebitda": text_or_null(less(costs.as_ref()).as_ref(), 2),
            "net_margin": text_or_null(of_revenue(actuals.read("net_income")?.as_ref()).as_ref(), 2),
        },
        "kpis": {
            "revenue_variance": text_or_null(more.as_ref(), 2),
            "cost_variance": text_or_null(costlier.as_ref(), 2),
            "forecast_accuracy": text_or_null(accuracy.as_ref(), 2),
        },
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({
            "company_id": "c1", "period": "2026-10", "revenue_forecast": 900000,
            "actuals": { "revenue": 1000000, "cogs": 600000, "opex": "250000", "net_income": 90000 },
            "budget": { "revenue": 950000, "cogs": 620000, "opex": 240000 },
        })
    }

    #[test]
    fn a_cost_above_its_budget_is_bad() {
        let out = report_from_json(&asked()).unwrap();
        let line = |place: usize, field: &str| out["variance_analysis"][place][field].clone();
        let names: Vec<Value> = (0..4).map(|place| line(place, "line_item")).collect();
        assert_eq!(names, ["revenue", "cogs", "opex", "net_income"]);
        let states: Vec<Value> = (0..4).map(|place| line(place, "status")).collect();
        assert_eq!(
            states,
            ["Favorable", "Favorable", "Unfavorable", "No budget"]
        );
        assert_eq!(line(1, "variance"), "-20000.00");
        assert_eq!(line(2, "variance_pct"), "4.17");
        // it is over by less than 5%
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn the_figures_at_the_top() {
        let out = report_from_json(&asked()).unwrap();
        let top = json!({ "total_revenue": "1000000.00", "total_costs": "850000.00", "gross_margin": "40.00",
                          "ebitda": "150000.00", "net_margin": "9.00" });
        assert_eq!(out["performance_summary"], top);
        let kpis = json!({ "revenue_variance": "5.26", "cost_variance": "-1.16", "forecast_accuracy": "90.00" });
        assert_eq!(out["kpis"], kpis);
    }

    #[test]
    fn without_a_budget_there_is_no_variance() {
        let out = report_from_json(&json!({ "actuals": { "revenue": 500 } })).unwrap();
        assert_eq!(out["variance_analysis"][0]["status"], "No budget");
        for figure in ["revenue_variance", "cost_variance", "forecast_accuracy"] {
            assert!(out["kpis"][figure].is_null(), "{figure}");
        }
        assert!(out["performance_summary"]["ebitda"].is_null());
    }

    #[test]
    fn a_line_much_worse_than_its_budget_is_reported() {
        let mut asked = asked();
        asked["actuals"] = json!({ "revenue": 800000, "transport": 90 });
        asked["budget"] = json!({ "revenue": 950000, "transport": 50 });
        let count = |asked: &Value| report_from_json(asked).unwrap()["recommendations"][0].clone();
        assert_eq!(
            count(&asked),
            "1 items significantly worse than budget - review drivers"
        );
        asked["cost_lines"] = json!(["transport"]);
        assert_eq!(
            count(&asked),
            "2 items significantly worse than budget - review drivers"
        );
        asked["actuals"]["transport"] = json!("much");
        assert!(report_from_json(&asked).unwrap_err().contains("transport"));
    }

    #[test]
    fn exactly_the_budget_is_on_budget() {
        let asked = json!({ "actuals": { "revenue": 100 }, "budget": { "revenue": "100.00" } });
        let out = report_from_json(&asked).unwrap();
        assert_eq!(out["variance_analysis"][0]["status"], "On budget");
        assert_eq!(out["kpis"]["revenue_variance"], "0.00");
    }
}

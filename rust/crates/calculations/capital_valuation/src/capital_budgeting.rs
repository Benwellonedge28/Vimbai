//! Which projects to put money in when there is not enough for all of them.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, percent, ratio, read, text, text_or_null};
use vimbai_common::Money;

use crate::appraisal::{worth, Worth};
use crate::irr::as_percentage;

#[derive(Debug, Clone, Deserialize)]
struct Project {
    id: String,
    initial_investment: Money,
    cash_flows: Vec<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct BudgetRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    planning_period: String,
    cost_of_capital: Money,
    capital_budget_limit: Option<Money>,
    projects: Vec<Project>,
}

/// The projects worth the most today that the money allows, five at most.
///
/// A project is accepted when it gives back more than it costs. The accepted ones are taken from the highest worth down, before
/// rounding, and by their id when two are worth the same. One that no longer fits is passed over for the next. Without
/// `capital_budget_limit` there is money for all. Until 2026-12-26 the limit was read and not used.
pub fn budget_from_json(payload: &Value) -> Result<Value, String> {
    let request: BudgetRequest = read(payload)?;
    if let Some(limit) = &request.capital_budget_limit {
        not_below_zero(limit, "capital_budget_limit")?;
    }
    let mut projects: Vec<(&Project, Worth)> = Vec::with_capacity(request.projects.len());
    for project in &request.projects {
        let worth = worth(
            &project.initial_investment,
            &project.cash_flows,
            &request.cost_of_capital,
        )
        .map_err(|why| format!("project {}: {why}", project.id))?;
        projects.push((project, worth));
    }
    let analysed: Vec<Value> = projects
        .iter()
        .map(|(project, worth)| {
            let (irr, irr_note) = as_percentage(&worth.rate);
            json!({
                "project_id": project.id,
                "initial_investment": as_sent(&project.initial_investment),
                "cash_flows": project.cash_flows.iter().map(as_sent).collect::<Vec<_>>(),
                "npv": text(&worth.net, 2),
                "irr": irr,
                "irr_note": irr_note,
                "payback_period": text_or_null(worth.payback.as_ref(), 2),
                "profitability_index": text(&worth.index, 4),
                "accept": worth.net > Money::zero(),
            })
        })
        .collect();
    let rates: Vec<Money> = projects
        .iter()
        .filter_map(|(_, worth)| worth.rate.clone().ok())
        .collect();
    let average = percent(&Money::sum(&rates), &Money::from_u64(rates.len() as u64));
    let total = Money::sum(
        projects
            .iter()
            .map(|(project, _)| &project.initial_investment),
    );

    projects.sort_by(|a, b| b.1.net.cmp(&a.1.net).then_with(|| a.0.id.cmp(&b.0.id)));
    let mut spent = Money::zero();
    let mut chosen = Vec::new();
    for (project, _) in projects
        .iter()
        .filter(|(_, worth)| worth.net > Money::zero())
    {
        let after = spent.plus(&project.initial_investment);
        if chosen.len() < 5
            && request
                .capital_budget_limit
                .as_ref()
                .is_none_or(|limit| after <= *limit)
        {
            spent = after;
            chosen.push(&project.id);
        }
    }
    Ok(json!({
        "company_id": request.company_id,
        "planning_period": request.planning_period,
        "projects_analyzed": analysed,
        "optimal_portfolio": chosen,
        "portfolio_investment": text(&spent, 2),
        "total_investment": text(&total, 2),
        "average_irr": text_or_null(average.as_ref(), 2),
        "recommendations": [
            "Focus on high NPV projects within budget constraints",
            "Consider project interdependencies",
            "Review IRR against cost of capital",
        ],
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct RankedProject {
    #[serde(default)]
    name: String,
    initial_investment: Money,
    annual_cash_flows: Vec<Money>,
    discount_rate: Option<Money>,
    strategic_value: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct AllocationRequest {
    #[serde(default)]
    company_id: String,
    capital_budget: Money,
    projects: Vec<RankedProject>,
}

/// The same with the strategy counted in: six tenths of what a project is worth today, and 4,000 for each point of strategic value.
///
/// Projects are taken by that score, highest first and then by name, and one that no longer fits is passed over for the next. The
/// score can choose a project that gives back less than it costs, so `total_npv` can be below zero. A project without a discount
/// rate or a strategic value gets no score, and what it needs is named in `not_scored`.
pub fn allocation_from_json(payload: &Value) -> Result<Value, String> {
    let request: AllocationRequest = read(payload)?;
    not_below_zero(&request.capital_budget, "capital_budget")?;
    let mut scored: Vec<(Money, &RankedProject, Worth, &Money)> = Vec::new();
    let mut not_scored = Vec::new();
    for project in &request.projects {
        match (&project.discount_rate, &project.strategic_value) {
            (Some(rate), Some(strategic)) => {
                let worth = worth(
                    &project.initial_investment,
                    &project.annual_cash_flows,
                    rate,
                )
                .map_err(|why| format!("project {}: {why}", project.name))?;
                let score = worth
                    .net
                    .times(&Money::from_i64(6))
                    .over(&Money::from_i64(10));
                let score = score.plus(&strategic.times(&Money::from_i64(4_000)));
                scored.push((score, project, worth, strategic));
            }
            (rate, strategic) => {
                let missing = [("discount_rate", rate), ("strategic_value", strategic)];
                let missing: Vec<&str> = missing
                    .iter()
                    .filter(|(_, of)| of.is_none())
                    .map(|(name, _)| *name)
                    .collect();
                not_scored.push(json!({ "name": project.name, "missing_figures": missing }));
            }
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    let (mut spent, mut net) = (Money::zero(), Money::zero());
    let (mut selected, mut rejected) = (Vec::new(), Vec::new());
    for (score, project, worth, strategic) in &scored {
        let (irr, irr_note) = as_percentage(&worth.rate);
        let shown = json!({
            "name": project.name,
            "initial_investment": as_sent(&project.initial_investment),
            "npv": text(&worth.net, 2),
            "irr": irr,
            "irr_note": irr_note,
            "profitability_index": text(&worth.index, 4),
            "strategic_value": as_sent(strategic),
            "score": text(score, 2),
        });
        let after = spent.plus(&project.initial_investment);
        if after <= request.capital_budget {
            spent = after;
            net = net.plus(&worth.net);
            selected.push(shown);
        } else {
            rejected.push(shown);
        }
    }
    Ok(json!({
        "id": vimbai_common::ids::service_id(),
        "company_id": request.company_id,
        "capital_budget": as_sent(&request.capital_budget),
        "selected_projects": selected,
        "rejected_projects": rejected,
        "not_scored": not_scored,
        "total_investment": text(&spent, 2),
        "total_npv": text(&net, 2),
        "utilization_pct": text_or_null(ratio(&spent.times(&Money::from_i64(100)), &request.capital_budget).as_ref(), 2),
        "ranking_method": "NPV_weighted_with_strategic_value",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(id: &str, cost: i64, flow: &str) -> Value {
        json!({ "id": id, "initial_investment": cost, "cash_flows": [flow] })
    }

    fn chosen(limit: Value, projects: &[Value]) -> Value {
        budget_from_json(
            &json!({ "cost_of_capital": 0, "capital_budget_limit": limit, "projects": projects }),
        )
        .unwrap()
    }

    #[test]
    fn the_worth_ranks_before_it_is_rounded() {
        let out = chosen(
            Value::Null,
            &[project("a", 100, "109.999"), project("b", 100, "110.001")],
        );
        assert_eq!(
            out["projects_analyzed"][0]["npv"],
            out["projects_analyzed"][1]["npv"]
        );
        assert_eq!(out["optimal_portfolio"], json!(["b", "a"]));
        let same = chosen(
            Value::Null,
            &[project("b", 100, "110"), project("a", 100, "110")],
        );
        assert_eq!(same["optimal_portfolio"], json!(["a", "b"]));
    }

    #[test]
    fn the_money_there_is_decides_how_many() {
        let projects = [
            project("big", 100, "150"),
            project("mid", 80, "120"),
            project("small", 20, "25"),
            project("bad", 10, "10"),
        ];
        assert_eq!(
            chosen(json!(120), &projects)["optimal_portfolio"],
            json!(["big", "small"])
        );
        assert_eq!(
            chosen(json!(120), &projects)["portfolio_investment"],
            "120.00"
        );
        assert_eq!(chosen(json!(120), &projects)["total_investment"], "210.00");
        assert_eq!(
            chosen(Value::Null, &projects)["optimal_portfolio"],
            json!(["big", "mid", "small"])
        );
        assert_eq!(chosen(json!(0), &projects)["optimal_portfolio"], json!([]));
        let six: Vec<Value> = (0..6).map(|at| project(&at.to_string(), 1, "2")).collect();
        assert_eq!(
            chosen(Value::Null, &six)["optimal_portfolio"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
    }

    #[test]
    fn the_rate_is_the_real_one() {
        let out = chosen(
            Value::Null,
            &[project("a", 100, "110"), project("b", 100, "130")],
        );
        assert_eq!(out["projects_analyzed"][0]["irr"], "10.00");
        assert_eq!(out["average_irr"], "20.00");
        assert!(chosen(Value::Null, &[])["average_irr"].is_null());
        let wrong = json!({ "cost_of_capital": 0, "projects": [project("x", 0, "1")] });
        assert!(budget_from_json(&wrong)
            .unwrap_err()
            .starts_with("project x"));
    }

    #[test]
    fn strategy_counts_in_the_score() {
        let one = |name: &str, cost: i64, flow: i64, strategic: i64| {
            json!({ "name": name, "initial_investment": cost, "annual_cash_flows": [flow], "discount_rate": 0,
                    "strategic_value": strategic })
        };
        let asked = json!({ "capital_budget": 200_000, "projects": [
            one("worth", 100_000, 110_000, 0), one("strategy", 100_000, 90_000, 5), one("late", 100_000, 105_000, 0),
            { "name": "open", "initial_investment": 1, "annual_cash_flows": [2] },
        ] });
        let out = allocation_from_json(&asked).unwrap();
        // 10,000 x 0.6 against -10,000 x 0.6 + 20,000
        assert_eq!(out["selected_projects"][0]["name"], "strategy");
        assert_eq!(out["selected_projects"][0]["score"], "14000.00");
        assert_eq!(out["selected_projects"][1]["score"], "6000.00");
        assert_eq!(out["rejected_projects"][0]["name"], "late");
        assert_eq!(out["total_npv"], "0.00");
        assert_eq!(out["utilization_pct"], "100.00");
        assert_eq!(
            out["not_scored"],
            json!([{ "name": "open", "missing_figures": ["discount_rate", "strategic_value"] }])
        );
    }
}

//! Whether a project gives back more than it costs, and how projects score against each other.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{above_zero, from_zero_to, hundredths, read, text, text_or_null};
use vimbai_common::Money;

use crate::irr::{as_percentage, rate_of};
use crate::time_value::all_today;

/// When the flows have given back what was paid, in periods and a part of one, and the period in which that is.
pub(crate) fn recovered(cost: &Money, flows: &[Money]) -> Option<(Money, usize)> {
    let mut so_far = Money::zero();
    for (before, flow) in flows.iter().enumerate() {
        let after = so_far.plus(flow);
        if after >= *cost && !flow.is_zero() {
            let part = cost.minus(&so_far).over(flow);
            return Some((Money::from_u64(before as u64).plus(&part), before + 1));
        }
        so_far = after;
    }
    None
}

/// What a project comes to. The cost is paid now, and the first flow comes one period from now.
pub(crate) struct Worth {
    pub today: Vec<Money>,
    pub net: Money,
    pub index: Money,
    pub rate: Result<Money, String>,
    pub payback: Option<Money>,
    pub discounted_payback: Option<Money>,
}

pub(crate) fn worth(cost: &Money, flows: &[Money], discount: &Money) -> Result<Worth, String> {
    above_zero(cost, "initial_investment")?;
    let today = all_today(flows, discount)?;
    let all = Money::sum(&today);
    Ok(Worth {
        net: all.minus(cost),
        index: all.over(cost),
        rate: rate_of(cost, flows),
        payback: recovered(cost, flows).map(|(time, _)| time),
        discounted_payback: recovered(cost, &today).map(|(time, _)| time),
        today,
    })
}

#[derive(Debug, Clone, Deserialize)]
struct ProjectRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    project_name: String,
    initial_investment: Money,
    cash_flows: Vec<Money>,
    discount_rate: Money,
    #[serde(default)]
    salvage_value: Money,
}

/// One project. What the equipment brings in at the end comes with the last flow.
///
/// A project that never gives back what it cost has no payback time, and flows without one rate have none. The reason is in
/// `irr_note`. Until 2026-12-26 both were 0, and the rate was a whole percentage above the real one.
pub fn project_from_json(payload: &Value) -> Result<Value, String> {
    let request: ProjectRequest = read(payload)?;
    let mut flows = request.cash_flows;
    let last = flows.last_mut().ok_or("cash_flows is required")?;
    *last = last.plus(&request.salvage_value);
    let cost = &request.initial_investment;
    let worth = worth(cost, &flows, &request.discount_rate)?;
    let (irr, irr_note) = as_percentage(&worth.rate);
    let net = worth.net.to_fixed(2);
    let recommendation = if worth.net > Money::zero() {
        match irr.as_str() {
            Some(rate) => {
                format!("Accept: NPV positive ({net}), IRR ({rate}%) exceeds discount rate")
            }
            None => format!("Accept: NPV positive ({net})"),
        }
    } else {
        format!("Reject: NPV is not above zero ({net})")
    };
    let mut so_far = cost.negate();
    let mut rows = Vec::with_capacity(flows.len());
    for (year, (flow, today)) in (1..).zip(flows.iter().zip(&worth.today)) {
        so_far = so_far.plus(flow);
        rows.push(json!({
            "year": year,
            "cash_flow": text(flow, 2),
            "discounted": text(today, 2),
            "cumulative": text(&so_far, 2),
        }));
    }
    Ok(json!({
        "id": vimbai_common::ids::service_id(),
        "company_id": request.company_id,
        "project_name": request.project_name,
        "npv": net,
        "irr": irr,
        "irr_note": irr_note,
        "payback_period": text_or_null(worth.payback.as_ref(), 2),
        "discounted_payback": text_or_null(worth.discounted_payback.as_ref(), 2),
        "profitability_index": text(&worth.index, 4),
        "recommendation": recommendation,
        "cash_flow_analysis": rows,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Scored {
    #[serde(default)]
    id: String,
    npv: Option<Money>,
    strategic_value: Option<Money>,
    risk_level: Option<Money>,
    environmental_impact: Option<Money>,
    social_impact: Option<Money>,
    governance_score: Option<Money>,
}

/// How much each part of the score counts. The four come to 1.
#[derive(Debug, Clone, Deserialize)]
struct Weights {
    financial: Money,
    strategic: Money,
    risk: Money,
    esg: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct ScoreRequest {
    #[serde(default)]
    company_id: String,
    projects: Vec<Scored>,
    weights: Option<Weights>,
}

/// Several projects, by a score.
///
/// - the financial score is a million of net present value to the point, without an end to it; strategy, environment, society and
///   governance are from 0 to 10, and the risk is a part of one;
/// - they weigh 0.4, 0.2, 0.2 and 0.2 for the last three together, or what the caller says, which has to come to 1;
/// - above 0.6 is `approve`, above 0.4 `review`, the rest `reject`. The best three to approve are named;
/// - a project with a figure missing gets no score and no place, and the figure is named. Until 2026-12-26 it got a good one.
pub fn investments_from_json(payload: &Value) -> Result<Value, String> {
    let request: ScoreRequest = read(payload)?;
    let weights = request.weights.unwrap_or_else(|| Weights {
        financial: hundredths(40),
        strategic: hundredths(20),
        risk: hundredths(20),
        esg: hundredths(20),
    });
    let one = Money::from_i64(1);
    let all = [
        &weights.financial,
        &weights.strategic,
        &weights.risk,
        &weights.esg,
    ];
    if Money::sum(all) != one || all.iter().any(|weight| weight.is_negative()) {
        return Err("the weights have to come to 1, and none can be below zero".to_string());
    }
    let ten = Money::from_i64(10);
    let mut results = Vec::with_capacity(request.projects.len());
    let mut places: Vec<(Money, &str, bool)> = Vec::new();
    for project in &request.projects {
        for (of, most, name) in [
            (&project.strategic_value, 10, "strategic_value"),
            (&project.risk_level, 1, "risk_level"),
            (&project.environmental_impact, 10, "environmental_impact"),
            (&project.social_impact, 10, "social_impact"),
            (&project.governance_score, 10, "governance_score"),
        ] {
            if let Some(of) = of {
                from_zero_to(of, most, &format!("{name} of {}", project.id))?;
            }
        }
        let part = |of: &Option<Money>| of.as_ref().map(|of| of.over(&ten));
        let scores = [
            (
                "npv",
                project
                    .npv
                    .as_ref()
                    .map(|npv| npv.over(&Money::from_i64(1_000_000))),
            ),
            ("strategic_value", part(&project.strategic_value)),
            (
                "risk_level",
                project.risk_level.as_ref().map(|risk| one.minus(risk)),
            ),
            ("environmental_impact", part(&project.environmental_impact)),
            ("social_impact", part(&project.social_impact)),
            ("governance_score", part(&project.governance_score)),
        ];
        let missing: Vec<&str> = scores
            .iter()
            .filter(|(_, score)| score.is_none())
            .map(|(name, _)| *name)
            .collect();
        let [financial, strategic, risk, environmental, social, governance] =
            scores.map(|(_, score)| score);
        let overall = (|| {
            let esg = Money::sum([
                environmental.as_ref()?,
                social.as_ref()?,
                governance.as_ref()?,
            ]);
            Some(Money::sum(&[
                financial.as_ref()?.times(&weights.financial),
                strategic.as_ref()?.times(&weights.strategic),
                risk.as_ref()?.times(&weights.risk),
                esg.times(&weights.esg).over(&Money::from_i64(3)),
            ]))
        })();
        let recommendation = overall.as_ref().map(|score| {
            if *score > hundredths(60) {
                "approve"
            } else if *score > hundredths(40) {
                "review"
            } else {
                "reject"
            }
        });
        let shown = |score: &Option<Money>| text_or_null(score.as_ref(), 2);
        results.push(json!({
            "project_id": project.id,
            "financial_score": shown(&financial),
            "strategic_score": shown(&strategic),
            "risk_score": shown(&risk),
            "environmental_score": shown(&environmental),
            "social_score": shown(&social),
            "governance_score": shown(&governance),
            "overall_score": text_or_null(overall.as_ref(), 4),
            "recommendation": recommendation,
            "missing_figures": missing,
        }));
        if let Some(score) = overall {
            places.push((score, &project.id, recommendation == Some("approve")));
        }
    }
    places.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    let approved: Vec<&str> = places
        .iter()
        .filter(|place| place.2)
        .take(3)
        .map(|place| place.1)
        .collect();
    let recommendations: &[&str] = if approved.is_empty() {
        &["No projects meet the approval threshold"]
    } else {
        &[
            "Prioritize highest scoring investments",
            "Review medium-scored projects for improvement",
            "Consider portfolio diversification",
        ]
    };
    Ok(json!({
        "company_id": request.company_id,
        "appraisal_results": results,
        "best_project": places.first().map(|place| place.1),
        "recommended_projects": approved,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(cost: i64, flows: &[i64], salvage: i64) -> Value {
        project_from_json(
            &json!({ "initial_investment": cost, "cash_flows": flows, "discount_rate": 0.1,
                                   "salvage_value": salvage }),
        )
        .unwrap()
    }

    #[test]
    fn a_project_that_gives_back_more_than_it_costs() {
        let out = project(100, &[55, 121], 0);
        assert_eq!(out["npv"], "50.00");
        assert_eq!(out["profitability_index"], "1.5000");
        // 100 = 55 / g + 121 / g², g = 1.40885...
        assert_eq!(out["irr"], "40.89");
        assert_eq!(out["payback_period"], "1.37");
        assert_eq!(out["discounted_payback"], "1.50");
        assert_eq!(
            out["recommendation"],
            "Accept: NPV positive (50.00), IRR (40.89%) exceeds discount rate"
        );
        assert_eq!(
            out["cash_flow_analysis"][1],
            json!({ "year": 2, "cash_flow": "121.00", "discounted": "100.00", "cumulative": "76.00" })
        );
    }

    #[test]
    fn the_first_year_can_pay_it_back_and_salvage_comes_last() {
        assert_eq!(project(100, &[200], 0)["payback_period"], "0.50");
        assert_eq!(project(100, &[0, 21], 100)["npv"], "0.00");
        assert_eq!(
            project(100, &[0, 21], 100)["recommendation"],
            "Reject: NPV is not above zero (0.00)"
        );
    }

    #[test]
    fn what_never_comes_back_has_no_payback() {
        let out = project(100, &[30, 50], 0);
        assert!(out["payback_period"].is_null());
        assert!(out["discounted_payback"].is_null());
        assert_eq!(out["irr"], "-12.72");
    }

    #[test]
    fn flows_with_more_than_one_rate_are_decided_by_their_worth() {
        let out = project_from_json(
            &json!({ "initial_investment": 100, "cash_flows": [230, -132], "discount_rate": 0.15 }),
        )
        .unwrap();
        assert!(out["irr"].is_null());
        assert!(out["irr_note"].as_str().unwrap().contains("more than one"));
        assert_eq!(out["recommendation"], "Accept: NPV positive (0.19)");
    }

    #[test]
    fn a_project_without_flows_a_cost_or_a_rate_is_refused() {
        for asked in [
            json!({ "initial_investment": 100, "cash_flows": [], "discount_rate": 0.1, "salvage_value": 5 }),
            json!({ "initial_investment": 0, "cash_flows": [1], "discount_rate": 0.1 }),
            json!({ "initial_investment": 100, "cash_flows": [1] }),
            json!({ "initial_investment": "x", "cash_flows": [1], "discount_rate": 0.1 }),
        ] {
            assert!(project_from_json(&asked).is_err(), "{asked}");
        }
    }

    fn scored(id: &str, npv: i64) -> Value {
        json!({ "id": id, "npv": npv, "strategic_value": 5, "risk_level": 0.5, "environmental_impact": 5,
                "social_impact": 5, "governance_score": 5 })
    }

    #[test]
    fn projects_are_placed_by_their_score() {
        // the rest is 0.3, and a million weighs 0.4
        let projects = [
            scored("low", 250_000),
            scored("b", 1_000_000),
            scored("a", 1_000_000),
            scored("mid", 750_000),
        ];
        let out = investments_from_json(&json!({ "projects": projects })).unwrap();
        let row = |at: usize| {
            (
                out["appraisal_results"][at]["overall_score"].clone(),
                out["appraisal_results"][at]["recommendation"].clone(),
            )
        };
        assert_eq!(row(0), (json!("0.4000"), json!("reject")));
        assert_eq!(row(1), (json!("0.7000"), json!("approve")));
        assert_eq!(row(3), (json!("0.6000"), json!("review")));
        assert_eq!(out["best_project"], "a");
        assert_eq!(out["recommended_projects"], json!(["a", "b"]));
    }

    #[test]
    fn a_missing_figure_gives_no_score() {
        let out = investments_from_json(&json!({ "projects": [{ "id": "p", "npv": 9_000_000 }] }))
            .unwrap();
        let row = &out["appraisal_results"][0];
        assert!(row["overall_score"].is_null() && row["recommendation"].is_null());
        assert_eq!(row["financial_score"], "9.00");
        assert_eq!(row["missing_figures"].as_array().unwrap().len(), 5);
        assert!(out["best_project"].is_null());
        assert_eq!(
            out["recommendations"],
            json!(["No projects meet the approval threshold"])
        );
    }

    #[test]
    fn weights_and_scores_have_to_be_possible() {
        let weights = json!({ "financial": 0.5, "strategic": 0.2, "risk": 0.2, "esg": 0.2 });
        assert!(investments_from_json(&json!({ "projects": [], "weights": weights })).is_err());
        let mut wrong = scored("p", 1);
        wrong["risk_level"] = json!(30);
        assert!(investments_from_json(&json!({ "projects": [wrong] }))
            .unwrap_err()
            .contains("risk_level of p"));
    }
}

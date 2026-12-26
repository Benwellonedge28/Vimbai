//! What a bank charges, how a company does against its goals, and how easily it pays its interest.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::{hundredths, percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Charge {
    #[serde(default)]
    date: String,
    #[serde(default)]
    description: String,
    amount: Money,
    #[serde(default)]
    category: String,
}

#[derive(Debug, Clone, Deserialize)]
struct FeesRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    #[serde(default)]
    bank_name: String,
    #[serde(default)]
    charges: Vec<Charge>,
    #[serde(default)]
    transaction_volume: u32,
    #[serde(default)]
    avg_balance: Money,
}

/// What the bank charged, by kind in the order the kinds were sent, with the five largest charges.
///
/// The advice comes when more than 20% of it is for being overdrawn, 15% for foreign money or 10% for keeping the account, when
/// a transaction costs more than 2, or when all of it is more than half a hundredth of the balance.
pub fn bank_fees_from_json(payload: &Value) -> Result<Value, String> {
    let request: FeesRequest = read(payload)?;
    let total = Money::sum(request.charges.iter().map(|charge| &charge.amount));
    let mut kinds: Vec<(&str, Money)> = Vec::new();
    for charge in &request.charges {
        match kinds.iter_mut().find(|kind| kind.0 == charge.category) {
            Some(kind) => kind.1 = kind.1.plus(&charge.amount),
            None => kinds.push((&charge.category, charge.amount.clone())),
        }
    }
    let each = ratio(
        &total,
        &Money::from_i64(i64::from(request.transaction_volume)),
    );
    let of_balance = percent(&total, &request.avg_balance);
    // charges of the same size stay in the order they were sent
    let mut largest: Vec<&Charge> = request.charges.iter().collect();
    largest.sort_by(|a, b| b.amount.cmp(&a.amount));
    largest.truncate(5);

    let much = |name: &str, limit: i64| {
        kinds
            .iter()
            .any(|(kind, sum)| *kind == name && *sum > total.times(&hundredths(limit)))
    };
    let mut advice = Vec::new();
    if much("overdraft", 20) {
        advice.push(
            "Overdraft fees are significant - consider arranging an overdraft facility".to_string(),
        );
    }
    if much("foreign_exchange", 15) {
        advice.push(
            "High FX charges - negotiate better rates or use multi-currency accounts".to_string(),
        );
    }
    if much("maintenance", 10) {
        advice.push(
            "Review account maintenance fees - negotiate waivers based on balance levels"
                .to_string(),
        );
    }
    if let Some(each) = each.as_ref().filter(|each| **each > Money::from_i64(2)) {
        let each = each.to_fixed(2);
        advice.push(format!(
            "Fee per transaction ({each}) is high - consider bulk processing"
        ));
    }
    if let Some(part) = of_balance.as_ref().filter(|part| **part > hundredths(50)) {
        let part = part.to_fixed(2);
        advice.push(format!(
            "Fee-to-balance ratio ({part}%) is high - switch to lower-cost banking"
        ));
    }
    if advice.is_empty() {
        advice.push("Bank fees are within acceptable ranges".to_string());
    }
    let largest: Vec<Value> = largest
        .iter()
        .map(|charge| {
            json!({
                "date": charge.date,
                "description": charge.description,
                "amount": text(&charge.amount, 2),
                "category": charge.category,
            })
        })
        .collect();
    let kinds: Map<String, Value> = kinds
        .iter()
        .map(|(kind, sum)| (kind.to_string(), text(sum, 2)))
        .collect();
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "bank_name": request.bank_name,
        "total_fees": text(&total, 2),
        "fee_by_category": kinds,
        "fee_per_transaction": text_or_null(each.as_ref(), 2),
        "fee_ratio_to_balance": text_or_null(of_balance.as_ref(), 2),
        "highest_charges": largest,
        "recommendations": advice,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Goal {
    #[serde(default)]
    kpi_id: String,
    #[serde(default)]
    kpi_name: String,
    current_value: Money,
    target: Money,
    #[serde(default)]
    previous_value: Option<Money>,
    #[serde(default)]
    unit: String,
    /// Costs, or customers that leave.
    #[serde(default)]
    lower_is_better: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct GoalsRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    reporting_period: String,
    #[serde(default)]
    kpis: Vec<Goal>,
}

/// Every goal: how much of it was reached, and whether it is better than last time.
///
/// - all of it is on track, from 90% it is at risk, and less is below target. When less is better, it is the target over the
///   figure;
/// - a goal of zero has no such part, and is left out of `overall_health`, which is the average of the others;
/// - without a figure of last time there is no trend.
///
/// Until 2026-12-26 a goal without a last figure had grown from zero, one that did not move was declining, and more customers
/// that leave were an improvement.
pub fn goals_from_json(payload: &Value) -> Result<Value, String> {
    let request: GoalsRequest = read(payload)?;
    let hundred = Money::from_i64(100);
    let ninety = Money::from_i64(90);
    let mut lines = Vec::new();
    let mut trends = Vec::new();
    let mut alerts = Vec::new();
    let mut parts = Vec::new();
    let (mut good, mut close, mut bad) = (0, 0, 0);
    for goal in &request.kpis {
        let (now, target) = (&goal.current_value, &goal.target);
        let reached = if goal.lower_is_better {
            percent(target, now)
        } else {
            percent(now, target)
        };
        let reached = reached.filter(|_| !target.is_zero());
        let status = match &reached {
            None => "No Target",
            Some(part) if *part >= hundred => {
                good += 1;
                "On Track"
            }
            Some(part) if *part >= ninety => {
                close += 1;
                "At Risk"
            }
            Some(part) => {
                bad += 1;
                let short = hundred.minus(part).to_fixed(1);
                alerts.push(if goal.lower_is_better {
                    format!("{} above target", goal.kpi_name)
                } else {
                    format!("{} below target by {short}%", goal.kpi_name)
                });
                "Below Target"
            }
        };
        lines.push(json!({
            "kpi_id": goal.kpi_id,
            "kpi_name": goal.kpi_name,
            "current": text(now, 2),
            "target": text(target, 2),
            "achievement": text_or_null(reached.as_ref(), 2),
            "unit": goal.unit,
            "status": status,
        }));
        parts.extend(reached);

        let before = goal.previous_value.as_ref();
        let change = before.map(|before| now.minus(before));
        let part = change
            .as_ref()
            .zip(before)
            .and_then(|(by, before)| percent(by, &before.abs()));
        let trend = change.as_ref().map(|change| {
            if change.is_zero() {
                "Unchanged"
            } else if change.is_negative() == goal.lower_is_better {
                "Improving"
            } else {
                "Declining"
            }
        });
        trends.push(json!({
            "kpi_name": goal.kpi_name,
            "current": text(now, 2),
            "previous": text_or_null(before, 2),
            "change": text_or_null(change.as_ref(), 2),
            "change_pct": text_or_null(part.as_ref(), 2),
            "trend": trend,
        }));
    }
    let health = ratio(
        &Money::sum(parts.iter()),
        &Money::from_i64(parts.len() as i64),
    );
    Ok(json!({
        "company_id": request.company_id,
        "period": request.reporting_period,
        "kpi_summary": {
            "total_kpis": request.kpis.len(),
            "on_track": good,
            "at_risk": close,
            "below_target": bad,
            "overall_health": text_or_null(health.as_ref(), 2),
        },
        "kpi_analysis": lines,
        "trend_analysis": trends,
        "alerts": alerts,
    }))
}

/// The least the lender accepts. One that was not sent is the usual one.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Limits {
    times_interest_earned: Money,
    debt_service_coverage_ratio: Money,
    cash_flow_to_debt: Money,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            times_interest_earned: hundredths(250),
            debt_service_coverage_ratio: hundredths(125),
            cash_flow_to_debt: hundredths(25),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct CoverageRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    ebit: Money,
    interest_expense: Money,
    #[serde(default)]
    principal_repayment: Money,
    #[serde(default)]
    lease_payments: Money,
    #[serde(default)]
    operating_cash_flow: Option<Money>,
    #[serde(default)]
    total_debt: Option<Money>,
    #[serde(default)]
    industry_benchmark: Option<Money>,
    #[serde(default)]
    covenant_limits: Limits,
}

/// How many times the profit before interest covers the interest, the interest with the repayments, and those with the leases.
///
/// - from 4 times the interest the risk is low, from 2 medium, and below that high;
/// - with nothing to pay there is no such figure, the condition is met, and the risk is low;
/// - the condition on the cash is null when the cash or the debt was not sent.
///
/// Until 2026-12-26 a company without any interest had a high risk and broke all its conditions.
pub fn coverage_from_json(payload: &Value) -> Result<Value, String> {
    let request: CoverageRequest = read(payload)?;
    let (profit, interest) = (&request.ebit, &request.interest_expense);
    let owed = [
        interest,
        &request.principal_repayment,
        &request.lease_payments,
    ];
    if owed.iter().any(|amount| amount.is_negative()) {
        return Err("interest, repayments and leases cannot be below zero".to_string());
    }
    let service = interest.plus(&request.principal_repayment);
    let times = ratio(profit, interest);
    let serviced = ratio(profit, &service);
    let fixed = ratio(profit, &service.plus(&request.lease_payments));
    let both = request
        .operating_cash_flow
        .as_ref()
        .zip(request.total_debt.as_ref());
    let cash = both.and_then(|(cash, debt)| ratio(cash, debt));
    let met = |figure: &Option<Money>, limit: &Money| {
        figure.as_ref().is_none_or(|figure| figure >= limit)
    };
    let at_least = |limit: i64| met(&times, &Money::from_i64(limit));
    let risk = match (at_least(4), at_least(2)) {
        (true, _) => "low",
        (_, true) => "medium",
        _ => "high",
    };
    let limits = &request.covenant_limits;
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "coverage_metrics": {
            "times_interest_earned": text_or_null(times.as_ref(), 2),
            "interest_coverage_ratio": text_or_null(times.as_ref(), 2),
            "debt_service_coverage_ratio": text_or_null(serviced.as_ref(), 2),
            "fixed_charge_coverage": text_or_null(fixed.as_ref(), 2),
            "cash_flow_to_debt": text_or_null(cash.as_ref(), 4),
        },
        "industry_benchmark": request.industry_benchmark,
        "risk_assessment": risk,
        "covenant_compliance": {
            "tie_covenant": met(&times, &limits.times_interest_earned),
            "dsr_covenant": met(&serviced, &limits.debt_service_coverage_ratio),
            "debt_to_cf": both.map(|_| met(&cash, &limits.cash_flow_to_debt)),
        },
        "recommendations": [
            if risk == "low" {
                "Interest coverage is healthy"
            } else {
                "Consider debt reduction strategies"
            },
            "Monitor covenant compliance",
            "Review refinancing options for lower interest costs",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fees() -> Value {
        let charge = |amount: i64, kind: &str| json!({ "amount": amount, "category": kind });
        json!({
            "company_id": "C1", "transaction_volume": 100, "avg_balance": 50000,
            "charges": [charge(100, "transaction"), charge(60, "overdraft"), charge(40, "foreign_exchange"),
                        charge(30, "maintenance"), charge(20, "wire"), charge(10, "transaction")],
        })
    }

    #[test]
    fn charges_are_added_up_by_kind() {
        let out = bank_fees_from_json(&fees()).unwrap();
        assert_eq!(out["total_fees"], "260.00");
        let kinds: Vec<&String> = out["fee_by_category"].as_object().unwrap().keys().collect();
        assert_eq!(
            kinds,
            [
                "transaction",
                "overdraft",
                "foreign_exchange",
                "maintenance",
                "wire"
            ]
        );
        assert_eq!(out["fee_by_category"]["transaction"], "110.00");
        assert_eq!(out["fee_per_transaction"], "2.60");
        assert_eq!(out["fee_ratio_to_balance"], "0.52");
        assert_eq!(out["highest_charges"].as_array().unwrap().len(), 5);
        assert_eq!(out["highest_charges"][4]["amount"], "20.00");
        let advice = out["recommendations"].as_array().unwrap();
        assert_eq!(advice.len(), 5);
        assert_eq!(
            advice[3],
            "Fee per transaction (2.60) is high - consider bulk processing"
        );
        assert_eq!(
            advice[4],
            "Fee-to-balance ratio (0.52%) is high - switch to lower-cost banking"
        );
    }

    #[test]
    fn a_cheap_bank_needs_no_advice() {
        let cheap = json!({ "charges": [{ "amount": 10, "category": "transaction" }], "transaction_volume": 100 });
        let out = bank_fees_from_json(&cheap).unwrap();
        assert_eq!(
            out["recommendations"],
            json!(["Bank fees are within acceptable ranges"])
        );
        assert_eq!(out["fee_per_transaction"], "0.10");
        assert!(out["fee_ratio_to_balance"].is_null());
    }

    fn goals(kpis: Value) -> Result<Value, String> {
        goals_from_json(&json!({ "company_id": "C1", "reporting_period": "2026-10", "kpis": kpis }))
    }

    #[test]
    fn a_goal_is_reached_or_not() {
        let out = goals(json!([
            { "kpi_name": "Margin", "current_value": 32, "target": 30, "previous_value": 28 },
            { "kpi_name": "Growth", "current_value": 94, "target": 100, "previous_value": 94 },
            { "kpi_name": "Reach", "current_value": 70, "target": 100 },
        ]))
        .unwrap();
        let first = &out["kpi_analysis"][0];
        assert_eq!(
            (&first["achievement"], &first["status"]),
            (&json!("106.67"), &json!("On Track"))
        );
        assert_eq!(out["kpi_analysis"][1]["status"], "At Risk");
        assert_eq!(out["kpi_analysis"][2]["status"], "Below Target");
        let summary = json!({ "total_kpis": 3, "on_track": 1, "at_risk": 1, "below_target": 1,
                              "overall_health": "90.22" });
        assert_eq!(out["kpi_summary"], summary);
        assert_eq!(out["trend_analysis"][0]["change_pct"], "14.29");
        assert_eq!(out["trend_analysis"][0]["trend"], "Improving");
        assert_eq!(out["trend_analysis"][1]["trend"], "Unchanged");
        assert!(out["trend_analysis"][2]["previous"].is_null());
        assert!(out["trend_analysis"][2]["trend"].is_null());
        assert_eq!(out["alerts"], json!(["Reach below target by 30.0%"]));
    }

    #[test]
    fn less_can_be_better() {
        let out = goals(
            json!([{ "kpi_name": "Churn", "current_value": 8, "target": 5, "previous_value": 6,
                                 "lower_is_better": true }]),
        )
        .unwrap();
        assert_eq!(out["kpi_analysis"][0]["achievement"], "62.50");
        assert_eq!(out["trend_analysis"][0]["trend"], "Declining");
        assert_eq!(out["alerts"], json!(["Churn above target"]));
    }

    #[test]
    fn a_goal_of_zero_has_no_part() {
        let out = goals(
            json!([{ "kpi_name": "New line", "current_value": 50, "target": 0, "previous_value": 0 }]),
        );
        let out = out.unwrap();
        assert!(out["kpi_analysis"][0]["achievement"].is_null());
        assert_eq!(out["kpi_analysis"][0]["status"], "No Target");
        assert!(out["kpi_summary"]["overall_health"].is_null());
        assert!(out["trend_analysis"][0]["change_pct"].is_null());
    }

    #[test]
    fn every_digit_of_a_goal_is_kept() {
        let whole = "123456789012345678901.55";
        let goal = json!([{ "current_value": whole, "target": whole, "previous_value": "123456789012345678900.05" }]);
        let out = goals(goal).unwrap();
        assert_eq!(out["kpi_analysis"][0]["current"], whole);
        assert_eq!(out["trend_analysis"][0]["change"], "1.50");
        assert_eq!(out["kpi_analysis"][0]["achievement"], "100.00");
        assert!(goals(json!([{ "current_value": "lots", "target": 30 }])).is_err());
    }

    fn loan(changed: Value) -> Value {
        let mut asked = json!({
            "company_id": "C1", "ebit": 500, "interest_expense": 100, "principal_repayment": 200,
            "lease_payments": 100, "operating_cash_flow": 400, "total_debt": 1000,
        });
        for (name, value) in changed.as_object().unwrap() {
            asked[name] = value.clone();
        }
        coverage_from_json(&asked).unwrap()
    }

    #[test]
    fn the_profit_covers_what_is_to_be_paid() {
        let out = loan(json!({}));
        let figures = json!({ "times_interest_earned": "5.00", "interest_coverage_ratio": "5.00",
                              "debt_service_coverage_ratio": "1.67", "fixed_charge_coverage": "1.25",
                              "cash_flow_to_debt": "0.4000" });
        assert_eq!(out["coverage_metrics"], figures);
        assert_eq!(out["risk_assessment"], "low");
        let met = json!({ "tie_covenant": true, "dsr_covenant": true, "debt_to_cf": true });
        assert_eq!(out["covenant_compliance"], met);
        assert!(out["industry_benchmark"].is_null());
        let strict = loan(json!({ "covenant_limits": { "times_interest_earned": 6 } }));
        assert_eq!(strict["covenant_compliance"]["tie_covenant"], false);
    }

    #[test]
    fn a_thin_profit_breaks_the_conditions() {
        let out = loan(json!({ "ebit": 150, "operating_cash_flow": 100 }));
        assert_eq!(out["risk_assessment"], "high");
        let met = json!({ "tie_covenant": false, "dsr_covenant": false, "debt_to_cf": false });
        assert_eq!(out["covenant_compliance"], met);
        assert_eq!(
            out["recommendations"][0],
            "Consider debt reduction strategies"
        );
    }

    #[test]
    fn with_nothing_to_pay_there_is_nothing_to_cover() {
        let out = coverage_from_json(&json!({ "ebit": 100, "interest_expense": 0 })).unwrap();
        assert!(out["coverage_metrics"]["times_interest_earned"].is_null());
        assert_eq!(out["risk_assessment"], "low");
        assert_eq!(out["covenant_compliance"]["tie_covenant"], true);
        assert!(out["covenant_compliance"]["debt_to_cf"].is_null());
        assert!(coverage_from_json(&json!({ "ebit": 1, "interest_expense": -1 })).is_err());
    }
}

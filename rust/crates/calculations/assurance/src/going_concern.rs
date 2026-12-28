//! Going concern assessment.
//!
//! The date is the caller's; the address `/calc/going-concern-assess` fills in today when it is not sent. Until 2026-12-26
//! it was always 2024-06-30.
//!
//! The risk count that decides the outcome looks at four indicators, not the six that are reported: arrears on dividends
//! and repayment extensions are disclosed but never move the verdict.

use serde_json::{Map, Value};
use vimbai_common::figures::{ratio, text_or_null};
use vimbai_common::Money;

use crate::{figure, hundredths, or_nothing};

/// A score out of a hundred, never below nothing or above it.
fn score(part: &Money) -> Money {
    let hundred = Money::from_i64(100);
    let score = part.times(&hundred).max_zero();
    if score > hundred {
        hundred
    } else {
        score
    }
}

fn covenants(payload: &Value, flag: &str) -> bool {
    payload
        .get("debt_covenants")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .any(|row| row.get(flag).and_then(Value::as_bool).unwrap_or(false))
        })
        .unwrap_or(false)
}

fn non_empty(payload: &Value, key: &str) -> bool {
    payload
        .get(key)
        .and_then(Value::as_array)
        .map(|rows| !rows.is_empty())
        .unwrap_or(false)
}

/// `POST /assess`.
pub fn assess(payload: &Value) -> Result<Value, String> {
    let financial = |key: &str| figure(payload.get("financial_data"), key);
    let cash = |key: &str| figure(payload.get("cash_flows"), key);
    let current_assets = financial("current_assets")?;
    let current_liabilities = financial("current_liabilities")?;

    let assets = current_assets.plus(&financial("non_current_assets")?);
    let liabilities = current_liabilities.plus(&financial("non_current_liabilities")?);
    let working_capital = current_assets.minus(&current_liabilities);
    let one = Money::from_i64(1);
    let current_ratio = if current_liabilities.is_zero() {
        current_assets
    } else {
        current_assets.over(&current_liabilities)
    };
    let debt_ratio = if assets.is_zero() {
        one.clone()
    } else {
        liabilities.over(&assets)
    };
    let liquidity_score = score(&current_ratio.minus(&hundredths(50)));
    let solvency_score = score(&one.minus(&debt_ratio));

    let mut debt = Money::zero();
    let rows = payload.get("debt_covenants").and_then(Value::as_array);
    for row in rows.into_iter().flatten() {
        debt = debt.plus(&figure(Some(row), "amount")?);
    }
    let cash_sent = payload
        .get("cash_flows")
        .and_then(|cash| cash.get("operating"))
        .is_some_and(|operating| !operating.is_null());
    let cash_flow = if cash_sent {
        let financing = or_nothing(payload.get("cash_flows"), "financing")?;
        Some(cash("operating")?.plus(&financing))
    } else {
        None
    };
    // how much of the debt the cash covers: no figure without cash figures, and none without a debt
    let cash_flow_adequacy = cash_flow.as_ref().and_then(|cash| ratio(cash, &debt));

    let negative_working_capital = working_capital.is_negative();
    let borrowing_agreement_breaches = covenants(payload, "breach");
    let covenant_violations = covenants(payload, "violation");
    let going_concern_modifications =
        or_nothing(payload.get("financial_data"), "going_concern_modifications")? > Money::zero();
    let arrears_on_dividends =
        or_nothing(payload.get("financial_data"), "dividend_arrears")? > Money::zero();
    let loan_repayment_extensions =
        or_nothing(payload.get("financial_data"), "extensions_granted")? > Money::zero();

    let risk_count = [
        negative_working_capital,
        borrowing_agreement_breaches,
        covenant_violations,
        going_concern_modifications,
    ]
    .iter()
    .filter(|flag| **flag)
    .count();

    let (result, material_uncertainty) = if risk_count >= 3 || liquidity_score < Money::from_i64(30)
    {
        ("high_risk", true)
    } else if risk_count >= 1 || liquidity_score < Money::from_i64(50) {
        ("medium_risk", false)
    } else {
        ("low_risk", false)
    };

    let mut mitigating = Vec::new();
    if non_empty(payload, "management_plans") {
        mitigating.push(Value::String(
            "Management has prepared mitigation plans".into(),
        ));
    }
    if non_empty(payload, "financing_arrangements") {
        mitigating.push(Value::String(
            "Committed financing facilities in place".into(),
        ));
    }
    if cash_flow.is_some_and(|cash| cash > Money::zero()) {
        mitigating.push(Value::String("Positive cash flow from operations".into()));
    }

    let mut out = Map::new();
    for key in ["company_id", "audit_id", "assessment_date"] {
        out.insert(key.into(), payload.get(key).cloned().unwrap_or(Value::Null));
    }
    out.insert(
        "risk_indicators".into(),
        serde_json::json!({
            "negative_working_capital": negative_working_capital,
            "borrowing_agreement_breaches": borrowing_agreement_breaches,
            "covenant_violations": covenant_violations,
            "going_concern_modifications": going_concern_modifications,
            "arrears_on_dividends": arrears_on_dividends,
            "loan_repayment_extensions": loan_repayment_extensions,
        }),
    );
    out.insert(
        "liquidity_score".into(),
        Value::from(liquidity_score.to_fixed(2)),
    );
    out.insert(
        "solvency_score".into(),
        Value::from(solvency_score.to_fixed(2)),
    );
    out.insert(
        "cash_flow_adequacy".into(),
        text_or_null(cash_flow_adequacy.as_ref(), 4),
    );
    out.insert("assessment_result".into(), Value::String(result.into()));
    out.insert(
        "material_uncertainty".into(),
        Value::Bool(material_uncertainty),
    );
    out.insert(
        "mitigating_factors".into(),
        if mitigating.is_empty() {
            serde_json::json!(["No specific mitigating factors identified"])
        } else {
            Value::Array(mitigating)
        },
    );
    out.insert(
        "conclusions".into(),
        serde_json::json!({
            "going_concern": if result == "high_risk" {
                "Basis for concern exists"
            } else {
                "No significant doubts"
            },
            "disclosure": if material_uncertainty {
                "Material uncertainty disclosure required"
            } else {
                "Standard disclosure"
            },
            "opinion_impact": if material_uncertainty {
                "Qualified or emphasis of matter"
            } else {
                "Unqualified"
            },
        }),
    );
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn payload() -> Value {
        json!({
            "company_id": "c-1", "audit_id": "gc-1",
            "financial_data": {
                "current_assets": 400_000.0, "non_current_assets": 600_000.0,
                "current_liabilities": 500_000.0, "non_current_liabilities": 700_000.0,
                "going_concern_modifications": 1.0
            },
            "debt_covenants": [
                {"amount": 200_000.0, "breach": true, "violation": false},
                {"amount": 100_000.0, "breach": false, "violation": true}
            ],
            "cash_flows": {"operating": 80_000.0, "financing": -20_000.0},
            "management_plans": ["Cost reduction"], "financing_arrangements": ["Overdraft"]
        })
    }

    #[test]
    fn three_indicators_mean_material_uncertainty() {
        let out = assess(&payload()).unwrap();
        assert_eq!(out["assessment_result"], json!("high_risk"));
        assert_eq!(out["material_uncertainty"], json!(true));
        assert_eq!(
            out["conclusions"]["opinion_impact"],
            json!("Qualified or emphasis of matter")
        );
    }

    #[test]
    fn the_assessment_date_is_the_callers() {
        let mut asked = payload();
        assert_eq!(assess(&asked).unwrap()["assessment_date"], json!(null));
        asked["assessment_date"] = json!("2026-12-26");
        assert_eq!(
            assess(&asked).unwrap()["assessment_date"],
            json!("2026-12-26")
        );
    }

    #[test]
    fn arrears_and_extensions_are_disclosed_but_do_not_count() {
        let out = assess(&json!({
            "company_id": "c-2", "audit_id": "gc-2",
            "financial_data": {
                "current_assets": 900_000.0, "non_current_assets": 100_000.0,
                "current_liabilities": 200_000.0, "non_current_liabilities": 100_000.0,
                "dividend_arrears": 1.0, "extensions_granted": 1.0
            },
            "debt_covenants": [], "cash_flows": {"operating": 50_000.0}
        }))
        .unwrap();
        assert_eq!(out["risk_indicators"]["arrears_on_dividends"], json!(true));
        assert_eq!(out["assessment_result"], json!("low_risk"));
    }

    #[test]
    fn without_a_debt_or_cash_figures_nothing_is_said_about_the_cash() {
        let out = assess(&json!({
            "company_id": "c-3", "audit_id": "gc-3",
            "financial_data": {"current_assets": 100.0, "current_liabilities": 20.0,
                "non_current_assets": 0, "non_current_liabilities": 0}
        }))
        .unwrap();
        assert!(out["cash_flow_adequacy"].is_null());
        assert_eq!(out["solvency_score"], json!("80.00"));
        // no cash figures were sent, so nobody can say the cash flow is positive
        assert_eq!(
            out["mitigating_factors"],
            json!(["No specific mitigating factors identified"])
        );
    }
}

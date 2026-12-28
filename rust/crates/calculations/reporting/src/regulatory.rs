//! What a bank files with its supervisor: the reference of the filing, and the checks that say whether it may be sent.
//!
//! Four of the seven filings have a limit to check. The other three, on related parties, money laundering and foreign money,
//! are only checked for having any figures at all.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::dates::date_after;
use vimbai_common::Money;

use crate::{read, text};
use vimbai_common::figures::Lines;

fn zimbabwe() -> String {
    "ZW".to_string()
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    company_id: String,
    report_type: String,
    #[serde(default)]
    period: String,
    #[serde(default = "zimbabwe")]
    jurisdiction: String,
    #[serde(default)]
    data: Map<String, Value>,
    /// The day the thirty days for sending it are counted from.
    #[serde(default)]
    prepared_on: Option<String>,
}

/// The filing. A limit whose figure was not sent is not kept, and an unknown kind of filing is refused.
///
/// Until 2026-12-26 a large exposure that was not sent was zero and within its limit, a filing on the adequacy of the capital was
/// not checked for it, and any other word was ready to be sent.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let capital = ("Capital Adequacy Ratio >= 12%", "capital_ratio", 12, true);
    let limit = match request.report_type.as_str() {
        "prudential" | "capital_adequacy" => Some(capital),
        "liquidity" => Some((
            "Liquidity Coverage Ratio >= 100%",
            "liquidity_ratio",
            100,
            true,
        )),
        "large_exposures" => Some((
            "Single exposure <= 25% of capital",
            "largest_exposure_pct",
            25,
            false,
        )),
        "related_party" | "aml" | "fx_exposure" => None,
        other => return Err(format!("report_type {other:?} is not known")),
    };
    let mut checks = Vec::new();
    let mut ready = !request.data.is_empty();
    if let Some((check, name, limit, at_least)) = limit {
        let figure = Lines::of(&request.data).read(name)?;
        let limit = Money::from_i64(limit);
        let pass = figure.as_ref().is_some_and(|figure| {
            if at_least {
                *figure >= limit
            } else {
                *figure <= limit
            }
        });
        ready &= pass;
        checks.push(json!({ "check": check, "value": figure, "pass": pass }));
    }
    let count = request.data.len();
    checks.push(json!({ "check": "Data completeness", "value": count, "pass": count > 0 }));

    let mut summary = Map::new();
    for (name, value) in &request.data {
        let shown = match value {
            Value::Number(number) => text(&Money::from_number(number).map_err(|why| why.0)?, 2),
            other => other.clone(),
        };
        summary.insert(name.clone(), shown);
    }
    let reference = format!(
        "REG-{}-{}-{}",
        request.jurisdiction,
        request.report_type.to_uppercase(),
        request.period.replace('-', "")
    );
    let deadline = match &request.prepared_on {
        Some(day) => Some(date_after(day, 30).ok_or("prepared_on is not a date")?),
        None => None,
    };
    Ok(json!({
        "id": request.id,
        "company_id": request.company_id,
        "report_type": request.report_type,
        "period": request.period,
        "jurisdiction": request.jurisdiction,
        "status": if ready { "ready_for_submission" } else { "validation_failed" },
        "filing_reference": reference,
        "summary": summary,
        "validation_checks": checks,
        "submission_deadline": deadline,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filing(kind: &str, data: Value) -> Value {
        report_from_json(&json!({
            "company_id": "c1", "report_type": kind, "period": "2026-09", "data": data, "prepared_on": "2026-11-02",
        }))
        .unwrap()
    }

    #[test]
    fn a_filing_has_a_reference_and_thirty_days() {
        let out = filing(
            "prudential",
            json!({ "tier_one": 1234.567, "capital_ratio": "14.5", "note": "draft" }),
        );
        assert_eq!(out["filing_reference"], "REG-ZW-PRUDENTIAL-202609");
        assert_eq!(out["submission_deadline"], "2026-12-02");
        assert_eq!(out["status"], "ready_for_submission");
        // in the order they were sent
        let names: Vec<&String> = out["summary"].as_object().unwrap().keys().collect();
        assert_eq!(names, ["tier_one", "capital_ratio", "note"]);
        assert_eq!(out["summary"]["tier_one"], "1234.57");
        assert_eq!(out["summary"]["note"], "draft");
    }

    #[test]
    fn a_limit_that_is_not_kept_stops_the_filing() {
        for kind in ["prudential", "capital_adequacy"] {
            let out = filing(kind, json!({ "capital_ratio": "11.9999" }));
            assert_eq!(out["status"], "validation_failed", "{kind}");
            assert_eq!(out["validation_checks"][0]["value"], "11.9999");
        }
        let exact = filing("large_exposures", json!({ "largest_exposure_pct": 25 }));
        assert_eq!(exact["status"], "ready_for_submission");
        let liquid = filing("liquidity", json!({ "liquidity_ratio": 99 }));
        assert_eq!(liquid["status"], "validation_failed");
    }

    #[test]
    fn a_limit_without_its_figure_is_not_kept() {
        let out = filing("large_exposures", json!({ "capital": 5 }));
        assert_eq!(out["status"], "validation_failed");
        assert!(out["validation_checks"][0]["value"].is_null());
        assert_eq!(out["validation_checks"][1]["pass"], true);
    }

    #[test]
    fn three_filings_are_checked_for_having_figures() {
        for kind in ["related_party", "aml", "fx_exposure"] {
            let out = filing(kind, json!({ "anything": 1 }));
            assert_eq!(out["validation_checks"].as_array().unwrap().len(), 1);
            assert_eq!(out["status"], "ready_for_submission");
            assert_eq!(filing(kind, json!({}))["status"], "validation_failed");
        }
        assert!(report_from_json(&json!({ "report_type": "other" })).is_err());
    }
}

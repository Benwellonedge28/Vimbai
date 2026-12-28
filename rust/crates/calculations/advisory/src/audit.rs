//! For an audit: prices between related companies, this year against the last, and how well the controls work.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Transfer {
    #[serde(default)]
    id: String,
    #[serde(default)]
    product_service: String,
    #[serde(default)]
    selling_entity: String,
    #[serde(default)]
    buying_entity: String,
    transaction_value: Money,
    /// What strangers would have paid, from and to.
    arm_length_range_min: Money,
    arm_length_range_max: Money,
    #[serde(default)]
    method: String,
}

#[derive(Debug, Clone, Deserialize)]
struct TransferRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    analysis_date: Option<String>,
    transactions: Vec<Transfer>,
}

/// Is each price within what strangers would have paid? `adjustment_needed` brings it to the nearest end of that range: it is
/// below zero for a price that is too high. The total does not look at the sign.
pub fn transfer_pricing_from_json(payload: &Value) -> Result<Value, String> {
    let request: TransferRequest = read(payload)?;
    let mut lines = Vec::new();
    let mut total = Money::zero();
    let mut good = 0;
    for deal in &request.transactions {
        let (value, low, high) = (
            &deal.transaction_value,
            &deal.arm_length_range_min,
            &deal.arm_length_range_max,
        );
        if low > high {
            return Err(format!(
                "transaction {}: the range ends before it starts",
                deal.id
            ));
        }
        let nearest = value.max(low).min(high);
        let change = nearest.minus(value);
        good += usize::from(change.is_zero());
        total = total.plus(&change.abs());
        lines.push(json!({
            "id": deal.id,
            "product_service": deal.product_service,
            "selling_entity": deal.selling_entity,
            "buying_entity": deal.buying_entity,
            "transaction_value": text(value, 2),
            "arm_length_range": [text(low, 2), text(high, 2)],
            "method": deal.method,
            "compliant": change.is_zero(),
            "adjustment_needed": text(&change, 2),
        }));
    }
    Ok(json!({
        "company_id": request.company_id,
        "analysis_date": request.analysis_date,
        "compliant_transactions": good,
        "non_compliant_transactions": lines.len() - good,
        "total_adjustment_needed": text(&total, 2),
        "transactions": lines,
        "documentation_required": [
            "Master File (OECD)",
            "Local File for each jurisdiction",
            "Country-by-Country report (if revenue threshold met)",
            "Benchmarking study supporting selected method",
        ],
    }))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Year {
    revenue: Option<Money>,
    gross_profit: Option<Money>,
    operating_expenses: Option<Money>,
    net_income: Option<Money>,
    total_assets: Option<Money>,
    total_liabilities: Option<Money>,
    equity: Option<Money>,
}

impl Year {
    fn gross_margin(&self) -> Option<Money> {
        ratio(self.gross_profit.as_ref()?, self.revenue.as_ref()?)
    }

    fn operating_margin(&self) -> Option<Money> {
        let left = self
            .gross_profit
            .as_ref()?
            .minus(self.operating_expenses.as_ref()?);
        ratio(&left, self.revenue.as_ref()?)
    }

    fn expense_ratio(&self) -> Option<Money> {
        ratio(self.operating_expenses.as_ref()?, self.revenue.as_ref()?)
    }

    fn return_on_assets(&self) -> Option<Money> {
        ratio(self.net_income.as_ref()?, self.total_assets.as_ref()?)
    }

    fn debt_to_equity(&self) -> Option<Money> {
        ratio(self.total_liabilities.as_ref()?, self.equity.as_ref()?)
    }
}

/// What is usual in the industry, by the names below.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Benchmarks {
    gross_margin: Option<Money>,
    operating_margin: Option<Money>,
    operating_expense_ratio: Option<Money>,
    roa: Option<Money>,
    debt_equity: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct ProceduresRequest {
    #[serde(default)]
    audit_id: String,
    current_data: Year,
    prior_period_data: Year,
    #[serde(default)]
    industry_benchmarks: Benchmarks,
}

/// Which way a figure went, in the two words for up and down.
fn trend(now: Option<&Money>, before: Option<&Money>, up: &str, down: &str) -> Value {
    match (now, before) {
        (Some(now), Some(before)) if now > before => json!(up),
        (Some(now), Some(before)) if now < before => json!(down),
        (Some(_), Some(_)) => json!("unchanged"),
        _ => Value::Null,
    }
}

/// Five ratios of this year against those of the last. A change of more than a fifth is unexpected and has to be explained.
///
/// - the change is worked out from the ratios as they are, before they are rounded, and is a part of the size of the old
///   one, so that it has the right sign after a loss as well;
/// - a ratio that cannot be worked out for both years is `not_comparable`, and lowers how far the whole can be relied on;
/// - what is usual in the industry is null when it was not sent.
///
/// Until 2026-12-26 `operating_margin` was the part of the revenue that the expenses take, which is now
/// `operating_expense_ratio`; missing figures were zero and as expected; and the same usual ratios stood for every industry.
pub fn procedures_from_json(payload: &Value) -> Result<Value, String> {
    let request: ProceduresRequest = read(payload)?;
    let (now, before) = (&request.current_data, &request.prior_period_data);
    let usual = &request.industry_benchmarks;
    let ratios = [
        (
            "gross_margin",
            now.gross_margin(),
            before.gross_margin(),
            &usual.gross_margin,
        ),
        (
            "operating_margin",
            now.operating_margin(),
            before.operating_margin(),
            &usual.operating_margin,
        ),
        (
            "operating_expense_ratio",
            now.expense_ratio(),
            before.expense_ratio(),
            &usual.operating_expense_ratio,
        ),
        (
            "return_on_assets",
            now.return_on_assets(),
            before.return_on_assets(),
            &usual.roa,
        ),
        (
            "debt_to_equity",
            now.debt_to_equity(),
            before.debt_to_equity(),
            &usual.debt_equity,
        ),
    ];
    let mut lines = Vec::new();
    let mut unexpected = Vec::new();
    let mut findings = Vec::new();
    let mut unknown = 0;
    for (name, now, before, usual) in &ratios {
        let both = now.as_ref().zip(before.as_ref());
        let change =
            both.and_then(|(now, before)| crate::percent(&now.minus(before), &before.abs()));
        let status = match &change {
            None => {
                unknown += 1;
                "not_comparable"
            }
            Some(change) if change.abs() > Money::from_i64(20) => {
                let change = change.to_fixed(2);
                findings.push(format!("Unusual {name} variance of {change}%"));
                unexpected.push(json!({ "ratio": name, "variance": change }));
                "significant_variance"
            }
            Some(_) => "within_expectations",
        };
        lines.push(json!({
            "ratio_name": name,
            "current_period": text_or_null(now.as_ref(), 4),
            "prior_period": text_or_null(before.as_ref(), 4),
            "industry_benchmark": usual,
            "variance_pct": text_or_null(change.as_ref(), 2),
            "status": status,
        }));
    }
    let reliance = match unexpected.len() + unknown {
        0 => "high",
        1 | 2 => "moderate",
        _ => "low",
    };
    if findings.is_empty() {
        findings.push("No significant unexpected variances identified".to_string());
    }
    let leverage = (now.debt_to_equity(), before.debt_to_equity());
    Ok(json!({
        "audit_id": request.audit_id,
        "ratio_analysis": lines,
        "trend_indicators": {
            "revenue_growth": trend(now.revenue.as_ref(), before.revenue.as_ref(), "increasing", "decreasing"),
            "profitability": trend(now.net_income.as_ref(), before.net_income.as_ref(), "improving", "declining"),
            "leverage": trend(leverage.0.as_ref(), leverage.1.as_ref(), "increasing", "decreasing"),
        },
        "unexpected_variances": unexpected,
        "analytical_findings": findings,
        "conclusion": format!("Analytical procedures completed; {reliance} reliance can be placed on them"),
        "reliance_level": reliance,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Control {
    #[serde(default)]
    id: String,
    #[serde(default)]
    description: String,
    #[serde(default, rename = "type")]
    kind: Option<String>,
    /// What the test found: `none`, `significant`, `material` or another word. Without it the control was not tested.
    #[serde(default)]
    deficiency: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct ControlsRequest {
    #[serde(default)]
    audit_id: String,
    #[serde(default)]
    controls_to_test: Vec<Control>,
}

/// How well the controls of a company work. A control with any fault does not work; only a material or a significant one makes
/// the whole ineffective.
///
/// Until 2026-12-26 a control without a result counted as one that works, a company without any controls was effective, and
/// every material fault got the same three pieces of advice about payments. The advice names the controls now.
pub fn controls_from_json(payload: &Value) -> Result<Value, String> {
    let request: ControlsRequest = read(payload)?;
    let mut lines = Vec::new();
    let mut advice = Vec::new();
    let (mut material, mut significant, mut effective, mut untested) = (0, 0, 0, 0);
    for control in &request.controls_to_test {
        let (result, severity) = match control.deficiency.as_deref() {
            None => {
                untested += 1;
                advice.push(format!(
                    "Test control {}: {}",
                    control.id, control.description
                ));
                ("not_tested", "none")
            }
            Some("none") => {
                effective += 1;
                ("effective", "none")
            }
            Some(found) => {
                advice.push(format!(
                    "Correct control {}: {}",
                    control.id, control.description
                ));
                let severity = match found {
                    "material" => {
                        material += 1;
                        "material_weakness"
                    }
                    "significant" => {
                        significant += 1;
                        "significant_deficiency"
                    }
                    _ => "none",
                };
                ("ineffective", severity)
            }
        };
        lines.push(json!({
            "control_id": control.id,
            "control_description": control.description,
            "control_type": control.kind.as_deref().unwrap_or("preventive"),
            "testing_result": result,
            "deficiency": control.deficiency,
            "severity": severity,
        }));
    }
    if advice.is_empty() {
        advice.push("Continue monitoring control effectiveness".to_string());
    }
    let tested = lines.len() - untested;
    Ok(json!({
        "audit_id": request.audit_id,
        "controls_tested": tested,
        "controls_not_tested": untested,
        "effective_controls": effective,
        "deficiencies_found": tested - effective,
        "material_weaknesses": material,
        "significant_deficiencies": significant,
        "control_test_results": lines,
        "overall_assessment": if material + significant > 0 {
            "ineffective_with_deficiencies"
        } else if untested > 0 || tested == 0 {
            "not_concluded"
        } else {
            "effective"
        },
        "remediation_recommendations": advice,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_outside_the_range_is_brought_to_its_nearest_end() {
        let deal = |id: &str, value: i64, low: i64, high: i64| json!({ "id": id, "transaction_value": value, "arm_length_range_min": low, "arm_length_range_max": high });
        let mut asked = json!({
            "company_id": "C1", "analysis_date": "2026-11-03",
            "transactions": [deal("T1", 100, 90, 110), deal("T2", 80, 90, 120), deal("T3", 130, 90, 120)],
        });
        let out = transfer_pricing_from_json(&asked).unwrap();
        assert_eq!(out["compliant_transactions"], 1);
        assert_eq!(out["non_compliant_transactions"], 2);
        assert_eq!(out["total_adjustment_needed"], "20.00");
        assert_eq!(out["transactions"][1]["adjustment_needed"], "10.00");
        assert_eq!(out["transactions"][2]["adjustment_needed"], "-10.00");
        assert_eq!(
            out["transactions"][0]["arm_length_range"],
            json!(["90.00", "110.00"])
        );
        asked["transactions"][0]["arm_length_range_min"] = json!(200);
        assert!(transfer_pricing_from_json(&asked)
            .unwrap_err()
            .contains("T1"));
    }

    fn years() -> Value {
        json!({
            "audit_id": "A1",
            "current_data": { "revenue": 1000, "gross_profit": 400, "operating_expenses": 250, "net_income": 120,
                              "total_assets": 2000, "total_liabilities": 800, "equity": 1200 },
            "prior_period_data": { "revenue": 900, "gross_profit": 380, "operating_expenses": 230, "net_income": 110,
                                   "total_assets": 1900, "total_liabilities": 750, "equity": 1150 },
            "industry_benchmarks": { "gross_margin": "0.35" },
        })
    }

    #[test]
    fn this_year_is_compared_with_the_last() {
        let out = procedures_from_json(&years()).unwrap();
        let line = |place: usize| &out["ratio_analysis"][place];
        let expected = [
            ("gross_margin", "0.4000", "0.4222", "-5.26"),
            ("operating_margin", "0.1500", "0.1667", "-10.00"),
            ("operating_expense_ratio", "0.2500", "0.2556", "-2.17"),
            ("return_on_assets", "0.0600", "0.0579", "3.64"),
            ("debt_to_equity", "0.6667", "0.6522", "2.22"),
        ];
        for (place, (name, now, before, change)) in expected.into_iter().enumerate() {
            assert_eq!(line(place)["ratio_name"], name);
            assert_eq!(line(place)["current_period"], now);
            assert_eq!(line(place)["prior_period"], before);
            assert_eq!(line(place)["variance_pct"], change);
            assert_eq!(line(place)["status"], "within_expectations");
        }
        assert_eq!(line(0)["industry_benchmark"], "0.35");
        assert!(line(1)["industry_benchmark"].is_null());
        assert_eq!(out["trend_indicators"]["leverage"], "increasing");
        assert_eq!(out["reliance_level"], "high");
    }

    #[test]
    fn a_large_change_is_a_finding() {
        let mut asked = years();
        asked["current_data"]["gross_profit"] = json!(700);
        let out = procedures_from_json(&asked).unwrap();
        assert_eq!(
            out["analytical_findings"][0],
            "Unusual gross_margin variance of 65.79%"
        );
        // 450 on 1,000 against 150 on 900
        assert_eq!(out["unexpected_variances"][1]["variance"], "170.00");
        assert_eq!(out["reliance_level"], "moderate");
    }

    #[test]
    fn a_figure_that_is_missing_cannot_be_as_expected() {
        let mut asked = years();
        asked["prior_period_data"] =
            json!({ "revenue": 1000, "net_income": -10, "total_assets": 100 });
        asked["current_data"]["net_income"] = json!(-120);
        let out = procedures_from_json(&asked).unwrap();
        assert_eq!(out["ratio_analysis"][0]["status"], "not_comparable");
        // from -10% to -6%: the loss became smaller
        assert_eq!(out["ratio_analysis"][3]["variance_pct"], "40.00");
        assert_eq!(out["trend_indicators"]["revenue_growth"], "unchanged");
        assert!(out["trend_indicators"]["leverage"].is_null());
        assert_eq!(out["reliance_level"], "low");
    }

    fn controls(found: &[Option<&str>]) -> Value {
        let one = |(place, found): (usize, &Option<&str>)| json!({ "id": format!("C{}", place + 1), "description": "Access", "deficiency": found });
        let all: Vec<Value> = found.iter().enumerate().map(one).collect();
        controls_from_json(&json!({ "audit_id": "a1", "controls_to_test": all })).unwrap()
    }

    #[test]
    fn a_material_fault_makes_the_whole_ineffective() {
        let out = controls(&[Some("none"), Some("significant"), Some("material")]);
        assert_eq!(out["controls_tested"], 3);
        assert_eq!(out["effective_controls"], 1);
        assert_eq!(out["material_weaknesses"], 1);
        assert_eq!(out["significant_deficiencies"], 1);
        assert_eq!(out["overall_assessment"], "ineffective_with_deficiencies");
        assert_eq!(out["control_test_results"][2]["control_type"], "preventive");
        let advice = ["Correct control C2: Access", "Correct control C3: Access"];
        assert_eq!(out["remediation_recommendations"], json!(advice));
    }

    #[test]
    fn a_small_fault_is_still_a_fault() {
        let out = controls(&[Some("minor")]);
        assert_eq!(out["effective_controls"], 0);
        assert_eq!(out["deficiencies_found"], 1);
        assert_eq!(
            out["control_test_results"][0]["testing_result"],
            "ineffective"
        );
        // it is not severe, so the whole still works
        assert_eq!(out["overall_assessment"], "effective");
    }

    #[test]
    fn a_control_that_was_not_tested_proves_nothing() {
        let out = controls(&[Some("none"), None]);
        assert_eq!(
            (&out["controls_tested"], &out["controls_not_tested"]),
            (&json!(1), &json!(1))
        );
        assert_eq!(out["deficiencies_found"], 0);
        assert_eq!(out["overall_assessment"], "not_concluded");
        assert_eq!(
            out["remediation_recommendations"],
            json!(["Test control C2: Access"])
        );
        assert_eq!(controls(&[])["overall_assessment"], "not_concluded");
        let good = controls(&[Some("none")]);
        assert_eq!(good["overall_assessment"], "effective");
        assert_eq!(
            good["remediation_recommendations"][0],
            "Continue monitoring control effectiveness"
        );
    }
}

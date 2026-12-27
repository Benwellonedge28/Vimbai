//! Due diligence scoring: a running risk count, not a weighted model.
//!
//! Each finding adds a fixed number of points - 20 for a loss, 15 for heavy leverage, 10 for customer
//! concentration, 5 per legal or regulatory item - and the rating is a threshold on that total. A
//! deal with a single legal issue and one red flag can therefore beat a profitable, unlevered target
//! with three small concerns, which is worth knowing before treating the rating as a judgement.
//!
//! A figure that was not sent says nothing, good or bad: its ratios are null and `missing_figures` names it. Until
//! 2026-12-26 a company without figures was called profitable. Without the main figures a low count of points is not a low
//! risk, so the rating is then `NOT_ENOUGH_FIGURES`.
//!
//! `assessment_date` is not minted here. The service stamped the wall clock, which a pure function
//! cannot reproduce; a caller that wants the field supplies it and it is echoed back.

use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::{figure, hundredths, or_nothing};

/// The figures that were sent, and the names of the ones that were not.
struct Figures<'a> {
    payload: &'a Value,
    missing: Vec<&'static str>,
}

impl Figures<'_> {
    fn read(&mut self, from: Option<&Value>, key: &'static str) -> Result<Option<Money>, String> {
        if from
            .and_then(|held| held.get(key))
            .is_none_or(Value::is_null)
        {
            if !self.missing.contains(&key) {
                self.missing.push(key);
            }
            return Ok(None);
        }
        figure(from, key).map(Some)
    }

    fn metric(&mut self, key: &'static str) -> Result<Option<Money>, String> {
        self.read(self.payload.get("financial_metrics"), key)
    }

    /// One figure over another, zero when there is nothing to divide by.
    fn ratio(&mut self, top: &'static str, bottom: &'static str) -> Result<Option<Money>, String> {
        let top = self.metric(top)?;
        let bottom = self.metric(bottom)?;
        Ok(top.zip(bottom).map(|(top, bottom)| top.over(&bottom)))
    }
}

/// Whether a figure is there and passes.
fn known(figure: &Option<Money>, passes: impl Fn(&Money) -> bool) -> bool {
    figure.as_ref().is_some_and(passes)
}

/// `POST /assess`.
pub fn assess(payload: &Value) -> Result<Value, String> {
    let mut figures = Figures {
        payload,
        missing: Vec::new(),
    };
    let net_income = figures.metric("net_income")?;
    let profit_margin = figures.ratio("net_income", "revenue")?;
    let debt_ratio = figures.ratio("total_debt", "total_assets")?;
    let customer_concentration = figures.read(Some(payload), "customer_concentration")?;
    let rateable = figures.missing.is_empty();
    let current_ratio = figures.ratio("current_assets", "current_liabilities")?;
    let roe = figures.ratio("net_income", "equity")?;
    let revenue_growth = figures.metric("revenue_growth")?;
    let supplier_concentration = figures.read(Some(payload), "supplier_concentration")?;
    let concentrated = known(&customer_concentration, |part| *part > hundredths(30));
    let key_person_risk = payload
        .get("key_person_risk")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let litigation_risk = or_nothing(Some(payload), "litigation_risk")?;
    let environmental_risk = payload
        .get("environmental_risk")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let legal_issues = payload
        .get("legal_issues")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let regulatory_flags = payload
        .get("regulatory_flags")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);

    let mut score = 0i64;
    let mut red = Vec::new();
    let mut green = Vec::new();

    if known(&net_income, Money::is_negative) {
        score += 20;
        red.push(Value::String("Negative profit margin detected".into()));
    } else if known(&net_income, |income| !income.is_zero()) {
        green.push(Value::String("Profitable operations".into()));
    }
    if known(&debt_ratio, |ratio| *ratio > hundredths(70)) {
        score += 15;
        red.push(Value::String("High leverage ratio".into()));
    } else if known(&debt_ratio, |ratio| *ratio < hundredths(40)) {
        green.push(Value::String("Conservative capital structure".into()));
    }
    if let Some(part) = customer_concentration.as_ref().filter(|_| concentrated) {
        score += 10;
        red.push(Value::String(format!(
            "High customer concentration: {}%",
            part.times(&Money::from_i64(100)).to_fixed(1)
        )));
    } else if customer_concentration.is_some() {
        green.push(Value::String("Diversified customer base".into()));
    }
    if key_person_risk {
        score += 10;
        red.push(Value::String("Key person dependency identified".into()));
    }
    if legal_issues > 0 {
        score += legal_issues as i64 * 5;
        red.push(Value::String(format!(
            "{legal_issues} legal issues identified"
        )));
    }
    if regulatory_flags > 0 {
        score += regulatory_flags as i64 * 5;
        red.push(Value::String(format!(
            "{regulatory_flags} regulatory concerns"
        )));
    }
    if environmental_risk {
        score += 15;
        red.push(Value::String("Environmental compliance risk".into()));
    }
    if litigation_risk > hundredths(50) {
        score += 10;
        red.push(Value::String("High litigation exposure".into()));
    }

    let rating = if score > 50 {
        "HIGH"
    } else if score > 25 {
        "MEDIUM"
    } else if rateable {
        "LOW"
    } else {
        "NOT_ENOUGH_FIGURES"
    };
    if score < 20 && rateable {
        green.push(Value::String("Low overall risk profile".into()));
    }

    let mut recommendations = Vec::new();
    if score > 40 {
        recommendations.push(Value::String(
            "Consider detailed investigation of flagged issues before proceeding".into(),
        ));
    }
    if concentrated {
        recommendations.push(Value::String(
            "Develop customer diversification plan as part of integration".into(),
        ));
    }
    if key_person_risk {
        recommendations.push(Value::String(
            "Implement retention agreements and succession planning".into(),
        ));
    }

    let strength = match (&profit_margin, &debt_ratio) {
        (Some(margin), Some(debt)) if *margin > hundredths(10) && *debt < hundredths(50) => {
            json!("Strong")
        }
        (Some(_), Some(_)) => json!("Weak"),
        _ => Value::Null,
    };
    let shown = |ratio: Option<Money>| ratio.map(|ratio| ratio.to_fixed(4));

    let mut out = Map::new();
    for key in ["target_id", "acquirer_id"] {
        out.insert(key.into(), payload.get(key).cloned().unwrap_or(Value::Null));
    }
    if let Some(date) = payload.get("assessment_date") {
        out.insert("assessment_date".into(), date.clone());
    }
    out.insert(
        "financial_health".into(),
        serde_json::json!({
            "profit_margin": shown(profit_margin),
            "debt_ratio": shown(debt_ratio),
            "current_ratio": shown(current_ratio),
            "roe": shown(roe),
            "revenue_growth": revenue_growth,
            "score": strength,
        }),
    );
    out.insert(
        "operational_risk".into(),
        serde_json::json!({
            "customer_concentration": customer_concentration,
            "supplier_concentration": supplier_concentration,
            "key_person_risk": key_person_risk,
            "cybersecurity_risk": payload
                .get("cybersecurity_risk")
                .cloned()
                .unwrap_or(Value::Null),
        }),
    );
    out.insert(
        "legal_compliance".into(),
        serde_json::json!({
            "legal_issues_count": legal_issues,
            "regulatory_flags_count": regulatory_flags,
            "litigation_risk": litigation_risk,
            "environmental_risk": environmental_risk,
        }),
    );
    out.insert("overall_risk_score".into(), Value::from(score));
    out.insert("risk_rating".into(), Value::String(rating.into()));
    out.insert("red_flags".into(), Value::Array(red));
    out.insert("green_flags".into(), Value::Array(green));
    out.insert("recommendations".into(), Value::Array(recommendations));
    if !figures.missing.is_empty() {
        out.insert("missing_figures".into(), json!(figures.missing));
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload() -> Value {
        json!({
            "target_id": "t-1", "acquirer_id": "a-1",
            "financial_metrics": {
                "revenue": 10_000_000.0, "net_income": 800_000.0, "total_debt": 5_000_000.0,
                "total_assets": 9_000_000.0, "current_assets": 3_000_000.0,
                "current_liabilities": 2_000_000.0, "equity": 4_000_000.0, "revenue_growth": 0.12
            },
            "legal_issues": ["Outstanding litigation"], "regulatory_flags": ["Data notice"],
            "customer_concentration": 0.45, "supplier_concentration": 0.2,
            "key_person_risk": true, "litigation_risk": 0.6,
            "environmental_risk": false, "cybersecurity_risk": "medium"
        })
    }

    #[test]
    fn findings_add_fixed_points() {
        let out = assess(&payload()).unwrap();
        // concentration 10 + key person 10 + 1 legal 5 + 1 regulatory 5 + litigation 10.
        // Leverage is 0.56, between the 0.4 bonus and the 0.7 penalty, so it scores nothing.
        assert_eq!(out["overall_risk_score"], json!(40));
        assert_eq!(out["risk_rating"], json!("MEDIUM"));
    }

    #[test]
    fn ratios_are_rounded_for_display_only() {
        let out = assess(&payload()).unwrap();
        assert_eq!(out["financial_health"]["profit_margin"], json!("0.0800"));
        assert_eq!(out["financial_health"]["debt_ratio"], json!("0.5556"));
        assert_eq!(out["financial_health"]["score"], json!("Weak"));
    }

    #[test]
    fn concentration_is_reported_to_one_decimal() {
        let out = assess(&payload()).unwrap();
        assert!(out["red_flags"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "High customer concentration: 45.0%"));
    }

    #[test]
    fn a_clean_target_carries_a_low_profile_flag_and_no_recommendations() {
        let out = assess(&json!({
            "target_id": "t-2", "acquirer_id": "a-1",
            "financial_metrics": {"revenue": 1_000.0, "net_income": 200.0,
                                  "total_debt": 100.0, "total_assets": 1_000.0,
                                  "current_assets": 400.0, "current_liabilities": 200.0,
                                  "equity": 800.0},
            "legal_issues": [], "regulatory_flags": [],
            "customer_concentration": 0.1, "key_person_risk": false, "litigation_risk": 0.0
        }))
        .unwrap();
        assert_eq!(out["risk_rating"], json!("LOW"));
        assert!(out["green_flags"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "Low overall risk profile"));
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn a_company_without_figures_is_not_called_profitable() {
        let out = assess(&json!({"target_id": "t-3", "acquirer_id": "a-1"})).unwrap();
        assert_eq!(out["financial_health"]["profit_margin"], json!(null));
        assert_eq!(out["financial_health"]["score"], json!(null));
        assert_eq!(out["green_flags"], json!([]));
        assert_eq!(out["risk_rating"], json!("NOT_ENOUGH_FIGURES"));
        let missing = out["missing_figures"].as_array().unwrap();
        assert!(missing.contains(&json!("net_income")));
        assert!(out.get("assessment_date").is_none());
    }

    #[test]
    fn a_figure_sent_as_text_counts_and_an_unreadable_one_is_refused() {
        let mut asked = payload();
        asked["financial_metrics"]["net_income"] = json!("-800000");
        let out = assess(&asked).unwrap();
        assert_eq!(out["financial_health"]["profit_margin"], json!("-0.0800"));
        assert_eq!(out["red_flags"][0], "Negative profit margin detected");
        asked["financial_metrics"]["net_income"] = json!("8OO");
        assert!(assess(&asked).unwrap_err().contains("net_income"));
    }
}

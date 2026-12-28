//! Fraud risk: the three legs of the fraud triangle, weighted into one score.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::read;

#[derive(Debug, Clone, Deserialize)]
pub struct FraudAssessmentRequest {
    #[serde(default)]
    pub audit_id: String,
    pub company_id: String,
    #[serde(default)]
    pub industry: String,
    #[serde(default)]
    pub company_size: String,
    #[serde(default)]
    pub financial_indicators: Map<String, Value>,
    #[serde(default)]
    pub management_characteristics: Vec<String>,
    #[serde(default)]
    pub internal_control_gaps: Vec<String>,
    #[serde(default)]
    pub prior_fraud_history: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FraudAssessment {
    pub audit_id: String,
    pub fraud_risk_score: String,
    pub risk_category: String,
    pub pressure_indicators: Vec<Value>,
    pub opportunity_indicators: Vec<Value>,
    pub rationalization_indicators: Vec<Value>,
    pub high_risk_areas: Vec<String>,
    pub recommended_procedures: Vec<String>,
    pub conclusion: String,
}

fn weight(hundredths: i64) -> Money {
    Money::from_i64(hundredths).over(&Money::from_i64(100))
}

fn indicator(category: &str, indicator: &str, risk_level: &str, hundredths: i64) -> Value {
    json!({
        "category": category,
        "indicator": indicator,
        "risk_level": risk_level,
        "weight": weight(hundredths).to_fixed(2),
    })
}

/// Assess fraud risk.
///
/// Preserved: `financial_indicators` and `industry` are accepted and never used,
/// so a request carrying alarming ratios scores the same as one with none. Only
/// prior history, a small company, management turnover, control gaps and
/// aggressive targets move the score. The weights are the service's own.
pub fn assess(request: &FraudAssessmentRequest) -> FraudAssessment {
    let mut pressure = Vec::new();
    let mut opportunity = Vec::new();
    let mut rationalization = Vec::new();
    let (mut pressure_score, mut opportunity_score, mut rationalization_score) = (0, 0, 0);

    if request.prior_fraud_history {
        pressure.push(indicator("pressure", "Prior fraud incidents", "high", 30));
        pressure_score += 30;
    }
    if request.company_size == "small" {
        pressure.push(indicator("pressure", "Limited resources", "medium", 20));
        pressure_score += 20;
    }
    if request
        .management_characteristics
        .iter()
        .any(|c| c == "high_turnover")
    {
        pressure.push(indicator("pressure", "Management turnover", "high", 25));
        pressure_score += 25;
    }
    if request.internal_control_gaps.len() > 3 {
        opportunity.push(indicator(
            "opportunity",
            "Multiple control deficiencies",
            "high",
            35,
        ));
        opportunity_score += 35;
    }
    if request
        .internal_control_gaps
        .iter()
        .any(|g| g == "segregation_of_duties")
    {
        opportunity.push(indicator(
            "opportunity",
            "Inadequate segregation",
            "high",
            30,
        ));
        opportunity_score += 30;
    }
    if request
        .management_characteristics
        .iter()
        .any(|c| c == "aggressive_targets")
    {
        rationalization.push(indicator(
            "rationalization",
            "Aggressive targets",
            "medium",
            20,
        ));
        rationalization_score += 20;
    }

    // the scores are whole hundredths, and the three weights 40, 40 and 20 of a hundred
    let total_score =
        weight(pressure_score * 40 + opportunity_score * 40 + rationalization_score * 20);
    let risk_category = if total_score >= Money::from_i64(70) {
        "high"
    } else if total_score >= Money::from_i64(40) {
        "medium"
    } else {
        "low"
    };

    let mut high_risk_areas = Vec::new();
    if opportunity_score > 30 {
        high_risk_areas.push("Revenue recognition".to_string());
        high_risk_areas.push("Management override".to_string());
    }
    if pressure_score > 30 {
        high_risk_areas.push("Financial position manipulation".to_string());
    }
    if rationalization_score > 20 {
        high_risk_areas.push("Expense capitalization".to_string());
    }

    FraudAssessment {
        audit_id: request.audit_id.clone(),
        fraud_risk_score: total_score.to_fixed(2),
        risk_category: risk_category.to_string(),
        pressure_indicators: if pressure.is_empty() {
            vec![indicator(
                "pressure",
                "No significant pressures identified",
                "low",
                0,
            )]
        } else {
            pressure
        },
        opportunity_indicators: if opportunity.is_empty() {
            vec![indicator(
                "opportunity",
                "Controls appear adequate",
                "low",
                0,
            )]
        } else {
            opportunity
        },
        rationalization_indicators: if rationalization.is_empty() {
            vec![indicator(
                "rationalization",
                "No concerning rationalization",
                "low",
                0,
            )]
        } else {
            rationalization
        },
        high_risk_areas: if high_risk_areas.is_empty() {
            vec!["No high risk areas identified".to_string()]
        } else {
            high_risk_areas
        },
        recommended_procedures: if risk_category == "high" {
            vec![
                "Enhanced management inquiry".to_string(),
                "Journal entry testing".to_string(),
                "Significant estimates review".to_string(),
                "Related party transaction testing".to_string(),
            ]
        } else {
            vec!["Standard substantive procedures".to_string()]
        },
        conclusion: format!(
            "Fraud risk assessed as {risk_category} with score of {}",
            total_score.to_fixed(2)
        ),
    }
}

pub fn assess_from_json(payload: &Value) -> Result<Value, String> {
    let request: FraudAssessmentRequest = read(payload)?;
    serde_json::to_value(assess(&request)).map_err(|error| error.to_string())
}

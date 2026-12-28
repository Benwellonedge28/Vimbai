//! Altman-style Z-score and the zone it falls in.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::Money;

use crate::{millionths, read};

#[derive(Debug, Clone, Deserialize)]
pub struct CompanyData {
    pub company_id: String,
    #[serde(default)]
    pub company_name: String,
    #[serde(default)]
    pub industry: String,
    #[serde(default)]
    pub working_capital: Money,
    pub total_assets: Money,
    #[serde(default)]
    pub ebit: Money,
    #[serde(default)]
    pub total_equity: Money,
    #[serde(default)]
    pub total_liabilities: Money,
    #[serde(default)]
    pub revenue: Money,
    #[serde(default)]
    pub retained_earnings: Money,
    #[serde(default)]
    pub market_cap: Money,
    #[serde(default)]
    pub current_assets: Money,
    #[serde(default)]
    pub current_liabilities: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DistressPrediction {
    pub company_id: String,
    pub z_score: String,
    pub z1: String,
    pub z2: String,
    pub z3: String,
    pub z4: String,
    pub z5: String,
    pub zone: String,
    pub probability_distress: String,
    pub years_to_distress: String,
    pub recommendation: String,
}

/// Predict distress.
///
/// Preserved: the weights are the original Altman set applied to *book* equity
/// (the classic model uses market value for the fourth term), the thresholds
/// differ for manufacturing, and years-to-distress steps in half years that were
/// presented as a forecast even though they come from fixed bands.
pub fn predict(company: &CompanyData) -> DistressPrediction {
    let assets = &company.total_assets;
    let weighted =
        |part: &Money, whole: &Money, weight| part.times(&millionths(weight)).over(whole);
    let parts = [
        weighted(&company.working_capital, assets, 1_200_000),
        weighted(&company.retained_earnings, assets, 1_400_000),
        weighted(&company.ebit, assets, 3_300_000),
        weighted(&company.total_equity, &company.total_liabilities, 600_000),
        weighted(&company.revenue, assets, 1_000_000),
    ];
    let z_score = Money::sum(&parts);

    let (safe, grey, probabilities) = if company.industry == "manufacturing" {
        (2_990_000, 1_810_000, ["0.03", "0.35", "0.95"])
    } else {
        (2_600_000, 1_500_000, ["0.05", "0.40", "0.90"])
    };
    let [when_safe, when_grey, when_distressed] = probabilities;
    let (zone, probability) = if z_score > millionths(safe) {
        ("SAFE", when_safe)
    } else if z_score > millionths(grey) {
        ("GREY", when_grey)
    } else {
        ("DISTRESS", when_distressed)
    };

    let (years, recommendation) = if z_score > Money::from_i64(3) {
        (
            "5.0",
            "Company is financially healthy. Continue monitoring and maintain current strategies.",
        )
    } else if z_score > Money::from_i64(2) {
        (
            "2.5",
            "Company shows signs of stress. Consider reviewing operations and improving liquidity.",
        )
    } else if z_score > Money::from_i64(1) {
        (
            "1.0",
            "High risk of distress. Urgent action needed - consider restructuring options.",
        )
    } else {
        (
            "0.5",
            "Near-term bankruptcy risk. Seek professional financial advice immediately.",
        )
    };
    let [z1, z2, z3, z4, z5] = parts.map(|part| part.to_fixed(2));
    DistressPrediction {
        company_id: company.company_id.clone(),
        z_score: z_score.to_fixed(2),
        z1,
        z2,
        z3,
        z4,
        z5,
        zone: zone.to_string(),
        probability_distress: probability.to_string(),
        years_to_distress: years.to_string(),
        recommendation: recommendation.to_string(),
    }
}

/// The company stands under `company`. A `model` may be sent and is not read: there is only this one.
pub fn predict_from_json(payload: &Value) -> Result<Value, String> {
    let company = payload.get("company").ok_or("company: it is missing")?;
    serde_json::to_value(predict(&read(company)?)).map_err(|error| error.to_string())
}

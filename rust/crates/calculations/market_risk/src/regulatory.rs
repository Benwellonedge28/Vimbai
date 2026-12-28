//! Regulatory capital, leverage and liquidity ratios.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::Money;

use crate::{millionths, read};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RegulatoryRatio {
    pub ratio_name: String,
    pub actual_value: String,
    pub minimum_required: String,
    pub buffer: String,
    pub compliant: bool,
}

impl RegulatoryRatio {
    fn new(name: &str, actual: &Money, minimum: Money, places: i64) -> RegulatoryRatio {
        RegulatoryRatio {
            ratio_name: name.to_string(),
            actual_value: actual.to_fixed(places),
            buffer: actual.minus(&minimum).to_fixed(places),
            compliant: *actual >= minimum,
            minimum_required: minimum.to_fixed(places),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegulatoryRequest {
    pub company_id: String,
    #[serde(default)]
    pub regulator_type: String,
    /// Common equity only. It is part of Tier 1.
    pub cet1_capital: Money,
    pub tier1_capital: Money,
    #[serde(default)]
    pub tier2_capital: Money,
    pub risk_weighted_assets: Money,
    pub total_capital: Money,
    pub total_assets: Money,
    pub liquid_assets: Money,
    pub net_loan: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RegulatoryResponse {
    pub company_id: String,
    pub regulator_type: String,
    pub capital_ratios: Vec<RegulatoryRatio>,
    pub liquidity_ratios: Vec<RegulatoryRatio>,
    pub leverage_ratios: Vec<RegulatoryRatio>,
    pub overall_compliance: String,
    pub recommendations: Vec<String>,
}

/// Calculate the ratios.
///
/// Until 2026-12-26 the CET1 row was measured with Tier 1 capital, because no
/// common-equity figure was asked for. Minimums are the service's own Basel-shaped
/// constants, not a regulator's published requirement for any particular jurisdiction.
pub fn calculate(request: &RegulatoryRequest) -> Result<RegulatoryResponse, String> {
    if request.cet1_capital > request.tier1_capital {
        return Err("cet1_capital: it is part of tier1_capital and cannot be more".to_string());
    }
    let cet1 = request.cet1_capital.over(&request.risk_weighted_assets);
    let tier1 = request.tier1_capital.over(&request.risk_weighted_assets);
    let total = request.total_capital.over(&request.risk_weighted_assets);
    let leverage = request.tier1_capital.over(&request.total_assets);
    let liquidity = request.liquid_assets.over(&request.net_loan);

    let capital_ratios = vec![
        RegulatoryRatio::new("CET1 Ratio", &cet1, millionths(45_000), 4),
        RegulatoryRatio::new("Tier 1 Ratio", &tier1, millionths(60_000), 4),
        RegulatoryRatio::new("Total Capital Ratio", &total, millionths(80_000), 4),
    ];
    let one = Money::from_i64(1);
    let liquidity_ratios = vec![RegulatoryRatio::new(
        "Liquidity Coverage Ratio",
        &liquidity,
        one,
        2,
    )];
    let least = millionths(30_000);
    let leverage_ratios = vec![RegulatoryRatio::new("Leverage Ratio", &leverage, least, 4)];

    let all_compliant = capital_ratios
        .iter()
        .chain(&liquidity_ratios)
        .chain(&leverage_ratios)
        .all(|ratio| ratio.compliant);
    let (overall, recommendations): (_, &[&str]) = if all_compliant {
        ("compliant", &["Continue monitoring regulatory ratios"])
    } else {
        (
            "non_compliant",
            &[
                "Maintain capital buffers above minimum requirements",
                "Monitor liquidity ratios regularly",
                "Review risk-weighted assets calculation",
            ],
        )
    };
    Ok(RegulatoryResponse {
        company_id: request.company_id.clone(),
        regulator_type: request.regulator_type.clone(),
        capital_ratios,
        liquidity_ratios,
        leverage_ratios,
        overall_compliance: overall.to_string(),
        recommendations: recommendations
            .iter()
            .map(|text| text.to_string())
            .collect(),
    })
}

pub fn calculate_from_json(payload: &Value) -> Result<Value, String> {
    let request: RegulatoryRequest = read(payload)?;
    serde_json::to_value(calculate(&request)?).map_err(|error| error.to_string())
}

//! Value at risk: weighted volatility, scaled by a diversification discount.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{millionths, read};

fn usual_volatility() -> Money {
    millionths(150_000)
}

fn one() -> Money {
    Money::from_i64(1)
}

fn one_day() -> i32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct Position {
    #[serde(default)]
    pub instrument: String,
    pub exposure: Money,
    #[serde(default = "usual_volatility")]
    pub volatility: Money,
    #[serde(default = "one")]
    pub correlation: Money,
}

/// A `confidence_level` may be sent and is not read: both 95% and 99% are always answered.
#[derive(Debug, Clone, Deserialize)]
pub struct VarRequest {
    pub company_id: String,
    #[serde(default)]
    pub portfolio_name: String,
    #[serde(default)]
    pub positions: Vec<Position>,
    #[serde(default = "one_day")]
    pub holding_period_days: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VarResult {
    pub company_id: String,
    pub portfolio_name: String,
    #[serde(serialize_with = "two_places")]
    pub total_exposure: Money,
    pub portfolio_volatility: String,
    #[serde(serialize_with = "two_places")]
    pub var_95: Money,
    #[serde(serialize_with = "two_places")]
    pub var_99: Money,
    #[serde(serialize_with = "two_places")]
    pub expected_shortfall: Money,
    #[serde(serialize_with = "two_places")]
    pub stress_loss_2sd: Money,
    #[serde(serialize_with = "two_places")]
    pub stress_loss_3sd: Money,
    pub risk_level: String,
}

/// Calculate VaR.
///
/// Preserved quirk, and the most important thing to know about this crate's risk
/// figures: the portfolio volatility is a weighted average discounted by a flat
/// 85%, so positions are only weakly diversified, and `correlation` is accepted and
/// never used. A portfolio that really is diversified will be over-reported here.
pub fn calculate(request: &VarRequest) -> Result<VarResult, String> {
    let total = Money::sum(request.positions.iter().map(|position| &position.exposure));
    let weighted: Vec<Money> = request
        .positions
        .iter()
        .map(|position| position.exposure.times(&position.volatility))
        .collect();
    // the volatility of the whole times the exposure, in money
    let swing = Money::sum(&weighted).times(&millionths(850_000));
    let days = Money::from_i64(request.holding_period_days.into())
        .square_root()
        .ok_or("holding_period_days: it cannot be below zero")?;
    let over_the_days = |times: i64| swing.times(&millionths(times)).times(&days);
    let var_95 = over_the_days(1_645_000);

    let ratio = var_95.over(&total);
    let risk_level = if ratio > millionths(200_000) {
        "high"
    } else if ratio > millionths(100_000) {
        "medium"
    } else {
        "low"
    };
    Ok(VarResult {
        company_id: request.company_id.clone(),
        portfolio_name: request.portfolio_name.clone(),
        portfolio_volatility: swing.over(&total).to_fixed(4),
        total_exposure: total,
        var_95,
        var_99: over_the_days(2_326_000),
        expected_shortfall: over_the_days(2_063_000),
        stress_loss_2sd: swing.times(&Money::from_i64(2)),
        stress_loss_3sd: swing.times(&Money::from_i64(3)),
        risk_level: risk_level.to_string(),
    })
}

pub fn calculate_from_json(payload: &Value) -> Result<Value, String> {
    let request: VarRequest = read(payload)?;
    serde_json::to_value(calculate(&request)?).map_err(|error| error.to_string())
}

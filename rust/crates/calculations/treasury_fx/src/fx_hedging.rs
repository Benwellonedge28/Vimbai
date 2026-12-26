//! FX exposure hedging analytics: simple exposure cover, portfolio hedge
//! assessment.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{above_zero, hundredths, percent, read, text, text_or_null};

/// Every figure is a number or a text; one that is not sent is zero.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FxExposureRequest {
    pub company_id: String,
    pub currency: String,
    pub exposure_amount: Money,
    pub hedge_ratio: Money,
    /// The rate of today. It has to be sent.
    pub spot_rate: Money,
    pub forward_rate: Money,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FxHedgeResult {
    pub company_id: String,
    pub currency: String,
    #[serde(serialize_with = "two_places")]
    pub exposure_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub hedged_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub unhedged_amount: Money,
    pub hedge_ratio: Money,
    pub forward_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub potential_loss_unhedged: Money,
    #[serde(serialize_with = "two_places")]
    pub hedge_cost_estimate: Money,
}

/// The one way this can fail: the spot rate was not sent, or is not above zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpotRateNeeded;

impl std::fmt::Display for SpotRateNeeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("spot_rate is needed and must be above zero")
    }
}

impl std::error::Error for SpotRateNeeded {}

/// `/hedge` on the FX service.
///
/// - without a forward rate the spot rate is used, so the possible loss is zero;
/// - the possible loss is an amount. Until 2026-12-26 it was 100 times too large;
/// - the hedge cost is a flat 0.2% of the hedged amount.
pub fn calculate_fx_hedge(req: &FxExposureRequest) -> Result<FxHedgeResult, SpotRateNeeded> {
    let spot = &req.spot_rate;
    if spot.is_zero() || spot.is_negative() {
        return Err(SpotRateNeeded);
    }
    let hedged = req.exposure_amount.times(&req.hedge_ratio);
    let unhedged = req.exposure_amount.minus(&hedged);
    let forward = if req.forward_rate.is_zero() {
        spot
    } else {
        &req.forward_rate
    };
    let loss = unhedged.times(&forward.minus(spot).abs()).over(spot);
    let cost = hedged
        .times(&Money::from_i64(2))
        .over(&Money::from_i64(1000));
    Ok(FxHedgeResult {
        company_id: req.company_id.clone(),
        currency: req.currency.clone(),
        exposure_amount: req.exposure_amount.clone(),
        hedged_amount: hedged,
        unhedged_amount: unhedged,
        hedge_ratio: req.hedge_ratio.clone(),
        forward_rate: forward.clone(),
        potential_loss_unhedged: loss,
        hedge_cost_estimate: cost,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct FxExposure {
    pub currency_pair: String,
    pub exposure_amount: Money,
    /// How much of the currency of the exposure one unit of the company's own currency is worth.
    pub spot_rate: Money,
    /// The swing of a year, as a part of 1.
    pub volatility: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CurrencyHedgingRequest {
    #[serde(default)]
    pub company_id: String,
    pub exposures: Vec<FxExposure>,
    pub current_hedge_ratio: Money,
    pub target_hedge_ratio: Money,
}

/// `/analyze`: how much is at risk in each currency, how much of it is covered, and what to buy or sell to get to the
/// target.
///
/// - an exposure is divided by its rate, which gives it in the company's own currency;
/// - what can be lost in 95 of 100 cases is 1.65 swings of a year on what is not covered. The currencies are added up as if
///   they all fell together, which is the careful side;
/// - a hedge costs a tenth of the swing of a year.
///
/// `risk_aversion` and `expected_rate` are accepted and not used, as before. Until 2026-12-26 a company that was covered
/// too much was never told to sell, and an exposure without a rate counted as nothing.
pub fn analyze_currency_hedge(req: &CurrencyHedgingRequest) -> Result<Value, String> {
    let one = Money::from_i64(1);
    let hundred = Money::from_i64(100);
    let open = one.minus(&req.current_hedge_ratio);
    let missing = req.target_hedge_ratio.minus(&req.current_hedge_ratio);

    let mut lines = Vec::new();
    let mut actions = Vec::new();
    let (mut total, mut at_risk) = (Money::zero(), Money::zero());
    for exposure in &req.exposures {
        above_zero(&exposure.spot_rate, "spot_rate")
            .map_err(|why| format!("{}: {why}", exposure.currency_pair))?;
        let own = exposure.exposure_amount.over(&exposure.spot_rate);
        let hedged = own.times(&req.current_hedge_ratio);
        let price = exposure.volatility.times(&hundredths(10));
        let falls = own
            .abs()
            .times(&exposure.volatility)
            .times(&hundredths(165));
        let falls_open = falls.times(&open.abs());
        let less = percent(&falls.minus(&falls_open), &falls);
        lines.push(json!({
            "currency_pair": exposure.currency_pair,
            "exposure_amount": text(&exposure.exposure_amount, 2),
            "exposure_usd": text(&own, 2),
            "spot_rate": exposure.spot_rate,
            "volatility": text(&exposure.volatility.times(&hundred), 2),
            "hedged_amount": text(&hedged, 2),
            "hedge_cost": text(&hedged.abs().times(&price), 2),
            "var_95": text(&falls, 2),
            "hedged_var": text(&falls_open, 2),
            "var_reduction": text_or_null(less.as_ref(), 2),
        }));
        let change = own.times(&missing);
        if !change.is_zero() {
            actions.push(json!({
                "currency_pair": exposure.currency_pair,
                "action": if missing.is_negative() { "SELL" } else { "BUY" },
                "amount": text(&change.abs(), 2),
                "instrument": "Forward",
                "estimated_cost": text(&change.abs().times(&price), 2),
            }));
        }
        total = total.plus(&own.abs());
        at_risk = at_risk.plus(&falls);
    }
    let at_risk_open = at_risk.times(&open.abs());

    let mut recommendations = Vec::new();
    if req.current_hedge_ratio < req.target_hedge_ratio.times(&hundredths(80)) {
        recommendations.push("Under-hedged - increase hedge ratio to target level");
    }
    if req.current_hedge_ratio > req.target_hedge_ratio.times(&hundredths(120)) {
        recommendations.push("Over-hedged - reduce hedge ratio to target level");
    }
    if at_risk_open > total.times(&hundredths(15)) {
        recommendations.push("VaR exceeds comfort level - consider increasing hedges");
    }
    Ok(json!({
        "company_id": req.company_id,
        "exposure_analysis": lines,
        "hedge_recommendations": actions,
        "portfolio_metrics": {
            "total_exposure_usd": text(&total, 2),
            "hedged_value_usd": text(&total.times(&req.current_hedge_ratio), 2),
            "current_hedge_ratio": text(&req.current_hedge_ratio.times(&hundred), 2),
            "target_hedge_ratio": text(&req.target_hedge_ratio.times(&hundred), 2),
            "var_portfolio_95": text(&at_risk, 2),
            "hedged_var_95": text(&at_risk_open, 2),
        },
        "recommendations": recommendations,
    }))
}

pub fn analyze_from_json(payload: &Value) -> Result<Value, String> {
    analyze_currency_hedge(&read(payload)?)
}

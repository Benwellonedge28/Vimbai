//! European option pricing: Black-Scholes, the greeks, and moneyness.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::black_scholes::{self, Terms};
use crate::{millionths, read};

fn call() -> String {
    "call".to_string()
}

fn one() -> Money {
    Money::from_i64(1)
}

/// An option with no kind is a call, and a contract with no notional is one unit.
#[derive(Debug, Clone, Deserialize)]
pub struct Option {
    /// `call`. Anything else is priced as a put, as the service did.
    #[serde(default = "call")]
    pub option_type: String,
    pub strike_price: Money,
    pub spot_price: Money,
    /// Years to expiry.
    pub time_to_expiry: Money,
    pub volatility: Money,
    pub risk_free_rate: Money,
    #[serde(default = "one")]
    pub notional: Money,
}

impl Option {
    fn is_call(&self) -> bool {
        self.option_type == "call"
    }

    /// Moneyness as the service named it.
    pub fn moneyness(&self) -> &'static str {
        if self.spot_price == self.strike_price {
            "ATM"
        } else if self.is_call() == (self.spot_price > self.strike_price) {
            "ITM"
        } else {
            "OTM"
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PricingRequest {
    pub company_id: String,
    #[serde(default)]
    pub options: Vec<Option>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PricingResponse {
    pub company_id: String,
    pub option_valuations: Vec<Value>,
    pub portfolio_summary: Value,
    pub greeks_summary: Value,
    pub recommendations: Vec<String>,
}

/// Price a set of European options.
///
/// Until 2026-12-26 theta, the loss of a day, was worked out with the wrong point of the curve, and for a put with the
/// wrong sign.
///
/// Preserved: the delta-hedging recommendation compares a notional-weighted delta against a notional-weighted
/// threshold, so a book with large notionals triggers it on almost any position.
pub fn price(request: &PricingRequest) -> Result<PricingResponse, String> {
    let hundred = Money::from_i64(100);
    let mut valuations = Vec::new();
    let mut totals = vec![Money::zero(); 6];

    for (place, option) in request.options.iter().enumerate() {
        let (spot, strike) = (&option.spot_price, &option.strike_price);
        let valued = black_scholes::value(&Terms {
            to_buy: option.is_call(),
            spot: spot.clone(),
            strike: strike.clone(),
            years: option.time_to_expiry.clone(),
            rate: option.risk_free_rate.clone(),
            volatility: option.volatility.clone(),
        })
        .map_err(|why| format!("option {}: {why}", place + 1))?;
        let ahead = if option.is_call() {
            spot.minus(strike)
        } else {
            strike.minus(spot)
        };
        let intrinsic = ahead.max_zero();
        valuations.push(json!({
            "type": option.option_type,
            "strike": strike.to_every_place(),
            "spot": spot.to_every_place(),
            "premium": valued.premium.to_fixed(4),
            "premium_pct": valued.premium.times(&hundred).over(spot).to_fixed(4),
            "moneyness": option.moneyness(),
            "delta": valued.delta.to_fixed(4),
            "gamma": valued.gamma.to_fixed(6),
            "theta": valued.theta.to_fixed(4),
            "vega": valued.vega.to_fixed(4),
            "intrinsic_value": intrinsic.to_every_place(),
            "time_value": valued.premium.minus(&intrinsic).to_fixed(4),
        }));
        let figures = [
            &valued.premium,
            &valued.delta,
            &valued.gamma,
            &valued.theta,
            &valued.vega,
            spot,
        ];
        for (total, figure) in totals.iter_mut().zip(figures) {
            *total = total.plus(&figure.times(&option.notional));
        }
    }
    let [premium, delta, gamma, theta, vega, spots] = &totals[..] else {
        return Err("the totals".to_string());
    };

    let mut recommendations = Vec::new();
    let notional = Money::sum(request.options.iter().map(|option| &option.notional));
    if delta.abs() > notional.times(&millionths(800_000)) {
        recommendations.push("High delta exposure - consider delta hedging".to_string());
    }
    if *gamma > millionths(100_000) {
        recommendations.push("Gamma risk elevated - monitor position closely".to_string());
    }
    if *theta < Money::from_i64(-10_000) {
        recommendations.push("Significant time decay - assess holding period".to_string());
    }

    Ok(PricingResponse {
        company_id: request.company_id.clone(),
        option_valuations: valuations,
        portfolio_summary: json!({
            "total_premium": premium.to_fixed(2),
            "option_count": request.options.len(),
            "avg_premium_pct": premium.times(&hundred).over(spots).to_fixed(4),
        }),
        greeks_summary: json!({
            "delta": delta.to_fixed(4),
            "gamma": gamma.to_fixed(6),
            "theta": theta.to_fixed(4),
            "vega": vega.to_fixed(4),
        }),
        recommendations,
    })
}

/// `/price` as JSON in, JSON out. `current_spot` was accepted by the endpoint and never used, so it is ignored here.
pub fn pricing_from_json(payload: &Value) -> Result<Value, String> {
    let request: PricingRequest = read(payload)?;
    serde_json::to_value(price(&request)?).map_err(|error| error.to_string())
}

//! Foreign exchange: a conversion, and a simple hedge calculation.
//!
//! The rate comes from the caller. There was a table of fixed rates here until 2026-12-26; a rate nobody sent is an error
//! now, and is never guessed.

use serde::Serialize;

use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, PartialEq)]
pub struct ConversionRequest {
    pub from_currency: String,
    pub to_currency: String,
    pub amount: Money,
    /// How much of the second currency one unit of the first is worth. Zero when it was not sent.
    pub rate: Money,
    pub rate_date: String,
}

impl ConversionRequest {
    pub fn new(
        from_currency: &str,
        to_currency: &str,
        amount: Money,
        rate: Money,
    ) -> ConversionRequest {
        ConversionRequest {
            from_currency: from_currency.to_string(),
            to_currency: to_currency.to_string(),
            amount,
            rate,
            rate_date: String::new(),
        }
    }

    pub fn on(mut self, rate_date: &str) -> ConversionRequest {
        self.rate_date = rate_date.to_string();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConversionResult {
    pub from_currency: String,
    pub to_currency: String,
    #[serde(serialize_with = "two_places")]
    pub amount: Money,
    pub rate: Money,
    #[serde(serialize_with = "two_places")]
    pub converted_amount: Money,
    pub rate_date: String,
}

/// A rate that was not sent, or that is not above zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateNeeded(pub &'static str);

impl std::fmt::Display for RateNeeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is needed and must be above zero", self.0)
    }
}

impl std::error::Error for RateNeeded {}

fn above_zero<'a>(rate: &'a Money, name: &'static str) -> Result<&'a Money, RateNeeded> {
    if rate.is_zero() || rate.is_negative() {
        return Err(RateNeeded(name));
    }
    Ok(rate)
}

/// Convert at the rate that was sent. A currency is always worth one of itself.
pub fn convert(
    request: &ConversionRequest,
    rate_date: &str,
) -> Result<ConversionResult, RateNeeded> {
    let one = Money::from_i64(1);
    let rate = if request.from_currency == request.to_currency {
        &one
    } else {
        above_zero(&request.rate, "rate")?
    };
    let date = if request.rate_date.is_empty() {
        rate_date.to_string()
    } else {
        request.rate_date.clone()
    };
    Ok(ConversionResult {
        from_currency: request.from_currency.clone(),
        to_currency: request.to_currency.clone(),
        amount: request.amount.clone(),
        rate: rate.clone(),
        converted_amount: request.amount.times(rate),
        rate_date: date,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct HedgeRequest {
    pub company_id: String,
    pub currency: String,
    pub exposure_amount: Money,
    pub hedge_ratio: Money,
    /// The rate of today, in the same units as the forward rate.
    pub spot_rate: Money,
    /// The agreed rate. Zero when there is none, which means the spot rate.
    pub forward_rate: Money,
}

impl HedgeRequest {
    pub fn new(
        company_id: &str,
        currency: &str,
        exposure_amount: Money,
        hedge_ratio: Money,
        spot_rate: Money,
    ) -> HedgeRequest {
        HedgeRequest {
            company_id: company_id.to_string(),
            currency: currency.to_string(),
            exposure_amount,
            hedge_ratio,
            spot_rate,
            forward_rate: Money::zero(),
        }
    }

    pub fn at_forward(mut self, forward_rate: Money) -> HedgeRequest {
        self.forward_rate = forward_rate;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HedgeResult {
    pub company_id: String,
    pub currency: String,
    #[serde(serialize_with = "two_places")]
    pub exposure_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub hedged_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub unhedged_amount: Money,
    pub hedge_ratio: Money,
    pub spot_rate: Money,
    pub forward_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub potential_loss_unhedged: Money,
    #[serde(serialize_with = "two_places")]
    pub hedge_cost_estimate: Money,
}

/// Hedge a currency exposure.
///
/// The possible loss is the uncovered part times how far the forward rate is from the spot rate, as a part of the spot
/// rate: 3.26% of 100,000 is 3,260.87. Until 2026-12-26 it was 100 times that. The 0.2% hedge cost is the service's
/// standing assumption, not a quoted price.
pub fn hedge(request: &HedgeRequest) -> Result<HedgeResult, RateNeeded> {
    let spot = above_zero(&request.spot_rate, "spot_rate")?;
    let hedged = request.exposure_amount.times(&request.hedge_ratio);
    let unhedged = request.exposure_amount.minus(&hedged);
    let forward = if request.forward_rate.is_zero() {
        spot.clone()
    } else {
        request.forward_rate.clone()
    };
    let potential_loss = unhedged.times(&forward.minus(spot).abs()).over(spot);
    let hedge_cost = hedged
        .times(&Money::from_i64(2))
        .over(&Money::from_i64(1000));

    Ok(HedgeResult {
        company_id: request.company_id.clone(),
        currency: request.currency.clone(),
        exposure_amount: request.exposure_amount.clone(),
        hedged_amount: hedged,
        unhedged_amount: unhedged,
        hedge_ratio: request.hedge_ratio.clone(),
        spot_rate: spot.round(6),
        forward_rate: forward.round(6),
        potential_loss_unhedged: potential_loss,
        hedge_cost_estimate: hedge_cost,
    })
}

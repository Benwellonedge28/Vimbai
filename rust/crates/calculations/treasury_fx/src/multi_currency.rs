//! The multi-currency service: a conversion less a spread, a transaction in the company's own currency, and what a hedge
//! costs and is worth. Every rate comes from the caller.

use serde::{Deserialize, Serialize, Serializer};
use vimbai_common::money::{every_place, two_places};
use vimbai_common::Money;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CurrencyConversionRequest {
    pub company_id: String,
    pub amount: Money,
    pub from_currency: String,
    pub to_currency: String,
    /// How much of the second currency one unit of the first is worth. It has to be sent.
    pub exchange_rate: Money,
    pub conversion_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CurrencyConversionResponse {
    pub company_id: String,
    #[serde(serialize_with = "every_place")]
    pub original_amount: Money,
    pub original_currency: String,
    #[serde(serialize_with = "every_place")]
    pub converted_amount: Money,
    pub target_currency: String,
    pub exchange_rate: Money,
    pub spread: Money,
    pub converted_at: String,
}

/// `/convert`, at the rate that was sent less a spread of 0.2% of it. The amount keeps every decimal place it gets.
///
/// Until 2026-12-26 a table of four fixed rates was used here, and a pair outside it was converted at 1. A rate that was
/// not sent is an error now. Changing a currency into itself costs nothing.
pub fn convert_less_spread(
    req: &CurrencyConversionRequest,
    converted_at: &str,
) -> Result<CurrencyConversionResponse, String> {
    let (rate, spread) = if req.from_currency == req.to_currency {
        (Money::from_i64(1), Money::zero())
    } else {
        above_zero(&req.exchange_rate, "exchange_rate")?;
        let part = Money::from_i64(2).over(&Money::from_i64(1000));
        (req.exchange_rate.clone(), req.exchange_rate.times(&part))
    };
    Ok(CurrencyConversionResponse {
        company_id: req.company_id.clone(),
        original_amount: req.amount.clone(),
        original_currency: req.from_currency.clone(),
        converted_amount: req.amount.times(&rate.minus(&spread)),
        target_currency: req.to_currency.clone(),
        exchange_rate: rate,
        spread,
        converted_at: converted_at.to_string(),
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TransactionRequest {
    pub company_id: String,
    pub transaction_id: String,
    pub amount: Money,
    pub currency: String,
    /// What it is, such as `sale` or `purchase`. Needed once it is settled, because a higher rate is a gain on money coming
    /// in and a loss on money going out.
    pub transaction_type: String,
    /// The currency the company keeps its accounts in. It has to be sent.
    pub functional_currency: String,
    /// What one unit of the transaction's currency was worth in it on the day of the transaction.
    pub exchange_rate: Money,
    /// The same on the day it was paid, when it has been.
    pub settlement_rate: Option<Money>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TransactionResponse {
    pub transaction_id: String,
    #[serde(serialize_with = "two_places")]
    pub amount_in_functional: Money,
    pub functional_currency: String,
    #[serde(serialize_with = "two_places")]
    pub fx_gain_loss: Money,
    pub exchange_rate_used: Money,
    /// Always `calculated`: nothing is written to the accounts here.
    pub booking_status: String,
}

fn above_zero(rate: &Money, name: &str) -> Result<(), String> {
    if rate.is_zero() || rate.is_negative() {
        return Err(format!("{name} is needed and must be above zero"));
    }
    Ok(())
}

/// `/transaction`: the amount in the company's own currency, and what was gained or lost if it was paid at another rate.
///
/// A transaction that is not paid yet has no gain or loss. Until 2026-12-26 everything was booked in US dollars at 1, with
/// a gain of 1% that nobody had made.
pub fn process_transaction(req: &TransactionRequest) -> Result<TransactionResponse, String> {
    if req.currency.is_empty() || req.functional_currency.is_empty() {
        return Err("currency and functional_currency are needed".to_string());
    }
    let mut rate = Money::from_i64(1);
    let mut gain = Money::zero();
    if req.currency != req.functional_currency {
        above_zero(&req.exchange_rate, "exchange_rate")?;
        rate = req.exchange_rate.clone();
        if let Some(settled) = &req.settlement_rate {
            above_zero(settled, "settlement_rate")?;
            let change = req.amount.times(&settled.minus(&rate));
            gain = match req.transaction_type.as_str() {
                "sale" | "invoice" | "receipt" => change,
                "purchase" | "bill" | "payment" | "expense" => change.negate(),
                other => {
                    return Err(format!(
                        "transaction_type {other} does not say whether money comes in or goes out; use sale, invoice, \
                         receipt, purchase, bill, payment or expense"
                    ))
                }
            };
        }
    }
    Ok(TransactionResponse {
        transaction_id: req.transaction_id.clone(),
        amount_in_functional: req.amount.times(&rate),
        functional_currency: req.functional_currency.clone(),
        fx_gain_loss: gain,
        exchange_rate_used: rate,
        booking_status: "calculated".to_string(),
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct HedgeRequest {
    pub company_id: String,
    /// What is at risk: above zero when the money will be received, below when it has to be paid.
    pub exposure_amount: Money,
    pub currency_pair: String,
    /// `forward`, `option` or another name.
    pub hedge_type: String,
    pub tenor: i32,
    pub notional: Money,
    /// The rate agreed in the hedge. It has to be sent.
    pub strike_rate: Money,
    /// The price of the hedge as a part of the notional amount: 0.02 is 2%.
    pub premium_rate: Option<Money>,
    /// The rate of today for the same date as the hedge.
    pub market_rate: Option<Money>,
    /// How much the hedge, and what it covers, changed in value over the same time.
    pub hedge_value_change: Option<Money>,
    pub exposure_value_change: Option<Money>,
}

/// A figure that needs something the caller did not send is `None`, and answered as null.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HedgeResponse {
    pub hedge_id: String,
    pub instrument_type: String,
    pub strike_rate: Money,
    #[serde(serialize_with = "two_places_or_null")]
    pub premium: Option<Money>,
    #[serde(serialize_with = "two_places_or_null")]
    pub effectiveness_ratio: Option<Money>,
    #[serde(serialize_with = "two_places_or_null")]
    pub mark_to_market: Option<Money>,
}

fn two_places_or_null<S: Serializer>(amount: &Option<Money>, out: S) -> Result<S::Ok, S::Error> {
    match amount {
        Some(amount) => two_places(amount, out),
        None => out.serialize_none(),
    }
}

/// `/hedge`: what a hedge costs, how well it covers and what it is worth now.
///
/// - the premium is the notional amount times `premium_rate`;
/// - the effectiveness is how much of the change in what is covered the hedge made good;
/// - the worth now is the notional amount times the distance between the strike and the market rate. An option is never
///   worth less than nothing, and the worth of the time it has left is not counted.
///
/// Until 2026-12-26 every hedge was answered with a strike of 1.10, an effectiveness of 95%, a premium of 2% and a worth of
/// 1.5% of the exposure.
pub fn create_hedge(req: &HedgeRequest, hedge_id: &str) -> Result<HedgeResponse, String> {
    above_zero(&req.strike_rate, "strike_rate")?;
    let worth = match &req.market_rate {
        Some(market) => {
            above_zero(market, "market_rate")?;
            let agreed = req.notional.times(&req.strike_rate.minus(market));
            let worth = if req.exposure_amount.is_negative() {
                agreed.negate()
            } else {
                agreed
            };
            Some(match req.hedge_type.as_str() {
                "option" => worth.max_zero(),
                _ => worth,
            })
        }
        None => None,
    };
    let effectiveness = match (&req.hedge_value_change, &req.exposure_value_change) {
        (Some(hedge), Some(exposure)) if !exposure.is_zero() => Some(hedge.over(exposure).negate()),
        _ => None,
    };
    Ok(HedgeResponse {
        hedge_id: hedge_id.to_string(),
        instrument_type: req.hedge_type.clone(),
        strike_rate: req.strike_rate.clone(),
        premium: req
            .premium_rate
            .as_ref()
            .map(|rate| req.notional.times(rate)),
        effectiveness_ratio: effectiveness,
        mark_to_market: worth,
    })
}

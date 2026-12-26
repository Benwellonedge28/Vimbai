#![forbid(unsafe_code)]
//! Treasury, currencies and derivatives: conversion, translation of a foreign company, hedges, swaps, forwards, options,
//! cash and liquidity. Stateless, no database, no clock.
//!
//! Everything is an exact decimal. A figure that needs something the caller did not send is answered as null, and one that
//! cannot be right is refused by name.

pub mod analytics;
pub mod cash;
pub mod cash_forecast;
pub mod credit_derivatives;
pub mod derivatives;
pub mod exotics;
pub mod forwards;
pub mod fx_hedging;
pub mod fx_rates;
pub mod fx_translation;
pub mod hedging_analytics;
pub mod liquidity;
pub mod multi_currency;
pub mod operations;
pub mod options;
pub mod payment_optimization;

use serde::de::DeserializeOwned;
use serde_json::Value;
use vimbai_common::Money;

#[cfg(test)]
mod tests;

/// How many places a figure keeps whose digits never end.
const PLACES: u16 = 34;

fn read<T: DeserializeOwned>(payload: &Value) -> Result<T, String> {
    T::deserialize(payload).map_err(|error| format!("invalid request: {error}"))
}

/// An amount in an answer, with so many decimal places.
fn text(amount: &Money, places: i64) -> Value {
    Value::String(amount.to_fixed(places))
}

/// The same, or null when it could not be worked out.
fn text_or_null(amount: Option<&Money>, places: i64) -> Value {
    amount.map_or(Value::Null, |amount| text(amount, places))
}

/// An amount in an answer as it was sent.
fn as_sent(amount: &Money) -> Value {
    Value::String(amount.to_every_place())
}

/// `part` as hundredths of `whole`, or nothing when there is no whole.
fn percent(part: &Money, whole: &Money) -> Option<Money> {
    ratio(&part.times(&Money::from_i64(100)), whole)
}

/// How many times `whole` goes into `part`, or nothing when there is no whole.
fn ratio(part: &Money, whole: &Money) -> Option<Money> {
    (!whole.is_zero()).then(|| part.over(whole))
}

/// So many hundredths.
fn hundredths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(100))
}

fn above_zero(amount: &Money, name: &str) -> Result<(), String> {
    if *amount > Money::zero() {
        Ok(())
    } else {
        Err(format!("{name} is needed and must be above zero"))
    }
}

/// What 1 to be paid after so many years is worth today, at a rate that is compounded without a pause.
fn discount(rate: &Money, years: &Money) -> Result<Money, String> {
    vimbai_market_risk::growth::e_to(&rate.times(years).negate(), PLACES)
}

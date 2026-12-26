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

use vimbai_common::figures::{
    above_zero, as_sent, hundredths, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

#[cfg(test)]
mod tests;

/// How many places a figure keeps whose digits never end.
const PLACES: u16 = 34;

/// What 1 to be paid after so many years is worth today, at a rate that is compounded without a pause.
fn discount(rate: &Money, years: &Money) -> Result<Money, String> {
    vimbai_market_risk::growth::e_to(&rate.times(years).negate(), PLACES)
}

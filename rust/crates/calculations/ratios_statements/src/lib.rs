#![forbid(unsafe_code)]
//! Ratios, statements and plans made from figures the caller already has. Nothing is kept, and there is no clock.
//!
//! Everything is an exact decimal. A figure that needs something the caller did not send is answered as null, with the name of
//! what is missing beside it, and nothing is made up in its place. A comparison is made before anything is rounded.
//!
//! Kept elsewhere, in one place each: the trading account in `vimbai_service_accounting::trading_account`, the suspense account in
//! `vimbai_service_accounting::suspense`, bank charges and the cover of interest in `vimbai_reporting::analysis`.

pub mod comparative;
pub mod consolidation;
pub mod income_statement;
pub mod investor_metrics;
pub mod management_accounts;
pub mod management_pack;
pub mod ratio_analysis;
pub mod statements;
pub mod trial_balance;
pub mod working_capital;

use serde_json::Value;
use vimbai_common::figures::{above_zero, percent, ratio, text_or_null};
use vimbai_common::Money;

/// The part over the whole. Without a whole above zero there is no such figure.
fn over(part: Option<&Money>, whole: Option<&Money>) -> Option<Money> {
    let whole = whole.filter(|whole| **whole > Money::zero())?;
    ratio(part?, whole)
}

/// The same in hundredths.
fn share(part: Option<&Money>, whole: Option<&Money>) -> Option<Money> {
    let whole = whole.filter(|whole| **whole > Money::zero())?;
    percent(part?, whole)
}

/// How many days of `flow` a balance stands for.
fn days(balance: Option<&Money>, flow: Option<&Money>, year: &Money) -> Option<Money> {
    over(balance.map(|balance| balance.times(year)).as_ref(), flow)
}

/// How far a figure moved, in hundredths of the size it had. From a loss of 4 to a loss of 2 is 50 better, not 50 worse.
fn moved(now: &Money, before: &Money) -> Option<Money> {
    percent(&now.minus(before), &before.abs())
}

fn plus(a: Option<&Money>, b: Option<&Money>) -> Option<Money> {
    a.zip(b).map(|(a, b)| a.plus(b))
}

fn minus(a: Option<&Money>, b: Option<&Money>) -> Option<Money> {
    a.zip(b).map(|(a, b)| a.minus(b))
}

/// The mean, when there is something to take it of and all of it is known.
fn mean(of: impl IntoIterator<Item = Option<Money>>) -> Option<Money> {
    let all: Option<Vec<Money>> = of.into_iter().collect();
    let all = all.filter(|all| !all.is_empty())?;
    Some(Money::sum(all.iter()).over(&Money::from_u64(all.len() as u64)))
}

fn shown(figure: Option<Money>, places: i64) -> Value {
    text_or_null(figure.as_ref(), places)
}

/// The days a year is counted as: 365 unless the caller says otherwise.
fn days_in_year(sent: Option<Money>) -> Result<Money, String> {
    let days = sent.unwrap_or_else(|| Money::from_i64(365));
    above_zero(&days, "days_in_year")?;
    Ok(days)
}

/// The figures as an object, or an error that says what was expected.
fn object<'a>(
    payload: &'a Value,
    what: &str,
) -> Result<&'a serde_json::Map<String, Value>, String> {
    payload
        .as_object()
        .ok_or_else(|| format!("{what} has to be an object"))
}

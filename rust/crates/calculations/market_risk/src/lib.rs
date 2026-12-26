//! Vimbai market and credit risk.
//!
//! Options pricing, VaR, credit rating with PD/LGD/EAD/ECL, fraud risk, distress
//! prediction and regulatory ratios. Stateless, no database, no clock.
//!
//! Everything is an exact decimal. Answers whose digits never end, such as the price of an option, are worked out to
//! [`black_scholes::PLACES`] places and rounded once, at the end.

#![forbid(unsafe_code)]

pub mod black_scholes;
pub mod credit;
pub mod distress;
pub mod fraud;
pub mod growth;
pub mod operational;
pub mod options;
pub mod regulatory;
pub mod var;

use serde::de::DeserializeOwned;
use serde_json::Value;
use vimbai_common::errors::CommonError;
use vimbai_common::money::amount_of;
use vimbai_common::numeric::approximation::Enclosure;
use vimbai_common::numeric::decimal::Decimal;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;

pub use credit::{
    analyze as analyze_credit_risk, financial_score, historical_pd, rate, Borrower, CreditRequest,
    CreditRiskResponse, Financials, HistoricalPd, Qualitative,
};
pub use distress::{predict as predict_distress, CompanyData, DistressPrediction};
pub use fraud::{assess as assess_fraud_risk, FraudAssessment, FraudAssessmentRequest};
pub use operational::assess as operational_risk_from_json;
pub use options::{price as price_options, Option, PricingRequest, PricingResponse};
pub use regulatory::{
    calculate as calculate_regulatory, RegulatoryRatio, RegulatoryRequest, RegulatoryResponse,
};
pub use var::{calculate as calculate_var, Position, VarRequest, VarResult};

#[cfg(test)]
mod tests;

/// The figure of that name, zero when it was not sent. One that cannot be read is refused by name.
fn figure(from: &Value, key: &str) -> Result<Money, String> {
    amount_of(from.get(key)).map_err(|why| format!("{key}: {why}"))
}

/// So many millionths.
fn millionths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(1_000_000))
}

fn read<T: DeserializeOwned>(payload: &Value) -> Result<T, String> {
    T::deserialize(payload).map_err(|error| format!("invalid request: {error}"))
}

/// Enough for one figure with sensible sizes. A power or a time far beyond them runs out of it, and is refused.
fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 20_000_000,
        bytes: 10_000_000,
    })
}

/// One end of an answer whose digits never end. The other end is as close as was asked.
fn one_end(answer: Result<Enclosure, CommonError>) -> Result<Money, String> {
    let answer = answer.map_err(|why| why.to_string())?;
    Ok(answer.lower().clone().into_money())
}

fn decimal(value: &Money) -> Result<Decimal, String> {
    Decimal::from_money(value).map_err(|why| why.to_string())
}

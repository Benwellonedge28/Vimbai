//! What insurance against somebody not paying is worth: a contract on one name (`CDS`) or on an index.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{above_zero, discount, hundredths, percent, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
pub struct CreditPosition {
    pub position_id: String,
    pub instrument_type: String,
    pub reference_entity: String,
    /// Above zero when the company insures somebody else and is paid for it, below zero when it bought the insurance.
    pub notional: Money,
    /// What is paid for it in a year, in hundredths of a percent.
    pub spread: Money,
    #[serde(default)]
    pub rating: String,
    pub maturity_years: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreditDerivativesRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub positions: Vec<CreditPosition>,
    pub risk_free_rate: Money,
    /// The part that is still paid when somebody fails, from 0 to below 1.
    pub recovery_rate: Money,
    /// What the market asks today for each name, in hundredths of a percent.
    pub credit_spreads: BTreeMap<String, Money>,
}

/// The market price of the insurance says how likely a failure is: spread / (1 - recovery) in a year. With that chance h
/// and the rate r, 1 paid every year for t years, for as long as nobody fails, is worth `(1 - e^-(r+h)t) / (r+h)` today.
///
/// - a position is worth its notional amount times the spread that was agreed less the spread of today, times that figure;
/// - the loss to expect is the notional amount times the spread of today, times that figure.
///
/// The one curve is flat: the same chance and the same rate in every year. A name without a spread of today is refused.
///
/// Until 2026-12-26 the loss was 1% of the notional amount for everybody, a contract on one name did not look at the market
/// at all, and one on an index was worth the same for one year as for ten.
pub fn analyze_credit_derivatives(req: &CreditDerivativesRequest) -> Result<Value, String> {
    let one = Money::from_i64(1);
    if req.recovery_rate.is_negative() || req.recovery_rate >= one {
        return Err("recovery_rate must be from 0 to below 1".to_string());
    }
    let lost = one.minus(&req.recovery_rate);
    let points = Money::from_i64(10_000);

    let mut lines = Vec::new();
    let (mut size, mut worth, mut loss, mut years) =
        (Money::zero(), Money::zero(), Money::zero(), Money::zero());
    for position in &req.positions {
        let name = &position.position_id;
        above_zero(&position.maturity_years, "maturity_years")
            .map_err(|why| format!("{name}: {why}"))?;
        let market = req
            .credit_spreads
            .get(&position.reference_entity)
            .ok_or_else(|| {
                format!(
                    "credit_spreads: there is none for {}",
                    position.reference_entity
                )
            })?;
        if market.is_negative() {
            return Err(format!(
                "credit_spreads: {} is below zero",
                position.reference_entity
            ));
        }
        let chance = market.over(&points.times(&lost));
        let falls = chance.plus(&req.risk_free_rate);
        let yearly = if falls.is_zero() {
            position.maturity_years.clone()
        } else {
            one.minus(&discount(&falls, &position.maturity_years)?)
                .over(&falls)
        };
        let ahead = position.spread.minus(market);
        let of_points =
            |spread: &Money| position.notional.times(spread).times(&yearly).over(&points);
        let value = of_points(&ahead);
        lines.push(json!({
            "position_id": position.position_id,
            "instrument": position.instrument_type,
            "reference_entity": position.reference_entity,
            "notional": text(&position.notional, 2),
            "current_spread": text(&position.spread, 2),
            "market_spread": text(market, 2),
            "spread_diff": text(&ahead, 2),
            "mtm": text(&value, 2),
            "mtm_pct": text_or_null(percent(&value, &position.notional.abs()).as_ref(), 4),
            "rating": position.rating,
        }));
        size = size.plus(&position.notional.abs());
        worth = worth.plus(&value);
        loss = loss.plus(&of_points(market));
        years = years.plus(&position.maturity_years);
    }
    let count = Money::from_u64(req.positions.len() as u64);
    let average = years.over(&count);
    let names: BTreeSet<_> = req
        .positions
        .iter()
        .map(|position| &position.reference_entity)
        .collect();

    let mut recommendations = Vec::new();
    if worth < size.times(&hundredths(-5)) {
        recommendations.push("Significant negative MTM - review counterparty credit risk");
    }
    if average > Money::from_i64(5) {
        recommendations.push("Long-dated credit exposure - monitor spread volatility");
    }
    Ok(json!({
        "company_id": req.company_id,
        "position_valuation": lines,
        "portfolio_exposure": {
            "total_notional": text(&size, 2),
            "net_mtm": text(&worth, 2),
            "exposure_count": req.positions.len(),
            "name_count": names.len(),
            "avg_maturity": text(&average, 2),
        },
        "cva_calculation": {
            "total_cva": text(&loss, 2),
            "cva_pct_notional": text_or_null(percent(&loss, &size).as_ref(), 4),
            "recovery_assumption": req.recovery_rate,
        },
        "recommendations": recommendations,
    }))
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    analyze_credit_derivatives(&read(payload)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({
            "company_id": "c1", "risk_free_rate": "0.05", "recovery_rate": "0.4",
            "credit_spreads": { "Bank A": "220", "CDX IG": "200" },
            "positions": [
                { "position_id": "p1", "instrument_type": "CDS", "reference_entity": "Bank A",
                  "notional": "5000000", "spread": "250", "rating": "BBB", "maturity_years": "5" },
                { "position_id": "p2", "instrument_type": "CDS_INDEX", "reference_entity": "CDX IG",
                  "notional": "2000000", "spread": "180", "rating": "A", "maturity_years": "3" },
            ],
        })
    }

    /// The expected amounts are from Python's decimal module.
    #[test]
    fn a_position_is_worth_the_spread_it_is_ahead_of_the_market() {
        let out = from_json(&asked()).unwrap();
        let [first, second] = [&out["position_valuation"][0], &out["position_valuation"][1]];
        assert_eq!(first["spread_diff"], "30.00");
        assert_eq!(first["mtm"], "60863.48");
        assert_eq!(second["spread_diff"], "-20.00");
        assert_eq!(second["mtm"], "-10617.56");
        assert_eq!(out["cva_calculation"]["total_cva"], "552507.81");
        assert_eq!(out["portfolio_exposure"]["avg_maturity"], "4.00");
    }

    #[test]
    fn insurance_that_was_bought_is_worth_the_opposite() {
        let sold = from_json(&asked()).unwrap();
        let mut asked = asked();
        asked["positions"][0]["notional"] = json!("-5000000");
        let bought = from_json(&asked).unwrap();
        let worth = |out: &Value| {
            let text = out["position_valuation"][0]["mtm"]
                .as_str()
                .unwrap()
                .to_string();
            Money::parse(&text).unwrap()
        };
        assert_eq!(worth(&bought), worth(&sold).negate());
    }

    #[test]
    fn without_a_rate_or_a_chance_of_failing_every_year_counts_in_full() {
        let mut asked = asked();
        asked["risk_free_rate"] = json!("0");
        asked["credit_spreads"] = json!({ "Bank A": "0", "CDX IG": "0" });
        let out = from_json(&asked).unwrap();
        assert_eq!(out["position_valuation"][0]["mtm"], "625000.00");
        assert_eq!(out["cva_calculation"]["total_cva"], "0.00");
    }

    #[test]
    fn a_name_without_a_market_spread_is_refused() {
        let mut asked = asked();
        asked["credit_spreads"] = json!({ "Bank A": "220" });
        assert!(from_json(&asked).unwrap_err().contains("CDX IG"));
        asked["recovery_rate"] = json!("1");
        assert!(from_json(&asked).unwrap_err().contains("recovery_rate"));
    }
}

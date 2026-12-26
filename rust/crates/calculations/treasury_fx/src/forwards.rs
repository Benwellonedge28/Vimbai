//! What forward contracts are worth: agreements to buy or sell a currency on a later day at a rate fixed now.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{above_zero, discount, hundredths, percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
pub struct ForwardContract {
    pub contract_id: String,
    pub currency_pair: String,
    /// Above zero when the company sells the currency, below zero when it buys.
    pub notional: Money,
    /// The rate on the day of the agreement.
    pub spot_rate: Money,
    /// The rate that was agreed.
    pub forward_rate: Money,
    pub years_to_delivery: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ForwardContractRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub contracts: Vec<ForwardContract>,
    pub current_spot_rate: Money,
    /// The rates of a year in both currencies, compounded without a pause. The domestic one is that of the currency the
    /// answers are in.
    pub risk_free_rate_domestic: Money,
    pub risk_free_rate_foreign: Money,
    #[serde(default)]
    pub volatility: Money,
    /// What the contracts are there to cover. Without it nobody can say how much of it they cover.
    #[serde(default)]
    pub exposure_amount: Option<Money>,
}

/// A contract is worth its amount times the rate that was agreed less the rate that would be agreed today for the same
/// day, counted back to today.
///
/// - `delta` is how much that moves when the rate of today goes up by 1;
/// - `gamma_risk` is how far the worth swings in a normal case until the delivery;
/// - `hedge_ratio` is the net amount of the contracts as a part of `exposure_amount`.
///
/// There is one rate of today in a request, so all its contracts have to be in the same pair.
///
/// Until 2026-12-26 every contract was taken to end in half a year, it was compared with the rate of today for today, and
/// the hedge ratio was the worth of the contracts over their size.
pub fn analyze_forward_contracts(req: &ForwardContractRequest) -> Result<Value, String> {
    let spot = &req.current_spot_rate;
    above_zero(spot, "current_spot_rate")?;
    let home = &req.risk_free_rate_domestic;
    let abroad = &req.risk_free_rate_foreign;
    let pair = req
        .contracts
        .first()
        .map(|contract| &contract.currency_pair);

    let mut lines = Vec::new();
    let (mut total, mut net, mut size) = (Money::zero(), Money::zero(), Money::zero());
    for contract in &req.contracts {
        let refused = |why: String| format!("{}: {why}", contract.contract_id);
        if Some(&contract.currency_pair) != pair {
            return Err(refused(
                "current_spot_rate is for one currency_pair only".to_string(),
            ));
        }
        let years = &contract.years_to_delivery;
        above_zero(years, "years_to_delivery").map_err(refused)?;
        let fair = spot.times(&discount(&abroad.minus(home), years).map_err(refused)?);
        let ahead = contract.forward_rate.minus(&fair);
        let value = contract
            .notional
            .times(&ahead)
            .times(&discount(home, years).map_err(refused)?);
        let moves = contract
            .notional
            .times(&discount(abroad, years).map_err(refused)?);
        let root = years.square_root().unwrap_or_else(Money::zero);
        let swing = moves.abs().times(spot).times(&req.volatility).times(&root);
        lines.push(json!({
            "contract_id": contract.contract_id,
            "currency_pair": contract.currency_pair,
            "notional": text(&contract.notional, 2),
            "spot_rate": contract.spot_rate,
            "forward_rate": contract.forward_rate,
            "market_value": text(&value, 2),
            "market_value_pct": text_or_null(percent(&value, &contract.notional.abs().times(spot)).as_ref(), 4),
            "theoretical_forward": text(&fair, 4),
            "forward_points": text(&contract.forward_rate.minus(&contract.spot_rate), 4),
            "delta": text(&moves.negate(), 2),
            "gamma_risk": text(&swing, 2),
        }));
        total = total.plus(&value);
        net = net.plus(&contract.notional);
        size = size.plus(&contract.notional.abs());
    }
    let buys = req
        .contracts
        .iter()
        .filter(|contract| contract.notional.is_negative())
        .count();
    let covers = req
        .exposure_amount
        .as_ref()
        .and_then(|at_risk| ratio(&net, at_risk));

    let mut recommendations = Vec::new();
    if total < size.times(spot).times(&hundredths(-10)) {
        recommendations
            .push("Significant unrealized loss - consider early termination or renegotiation");
    }
    if let Some(covers) = &covers {
        if *covers < hundredths(50) {
            recommendations.push("Under-hedged position - consider adding forward contracts");
        }
        if *covers > hundredths(120) {
            recommendations.push("Over-hedged - reduce exposure to avoid speculative position");
        }
    }
    Ok(json!({
        "company_id": req.company_id,
        "portfolio_valuation": { "total_mtm": text(&total, 2), "total_exposure": text(&size, 2) },
        "contract_analysis": lines,
        "exposure_summary": {
            "long_contracts": buys,
            "short_contracts": req.contracts.len() - buys,
            "total_exposure": text(&size, 2),
            "net_mtm": text(&total, 2),
            "hedge_ratio": text_or_null(covers.as_ref(), 4),
        },
        "recommendations": recommendations,
    }))
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    analyze_forward_contracts(&read(payload)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({
            "company_id": "c1", "current_spot_rate": "26.5", "risk_free_rate_domestic": "0.12",
            "risk_free_rate_foreign": "0.05", "volatility": "0.15", "exposure_amount": "1000000",
            "contracts": [
                { "contract_id": "f1", "currency_pair": "USD/ZWG", "notional": "500000", "spot_rate": "25",
                  "forward_rate": "28", "years_to_delivery": "0.5" },
                { "contract_id": "f2", "currency_pair": "USD/ZWG", "notional": "-250000", "spot_rate": "26",
                  "forward_rate": "28", "years_to_delivery": "1" },
            ],
        })
    }

    /// The expected amounts are from Python's decimal module.
    #[test]
    fn a_contract_is_compared_with_the_forward_rate_of_today() {
        let out = from_json(&asked()).unwrap();
        let [sold, bought] = [&out["contract_analysis"][0], &out["contract_analysis"][1]];
        assert_eq!(sold["theoretical_forward"], "27.4439");
        assert_eq!(sold["market_value"], "261847.14");
        assert_eq!(sold["delta"], "-487654.96");
        assert_eq!(sold["gamma_risk"], "1370675.90");
        assert_eq!(sold["forward_points"], "3.0000");
        // the later delivery has a higher forward rate, and the company buys below it
        assert_eq!(bought["theoretical_forward"], "28.4215");
        assert_eq!(bought["market_value"], "93451.88");
    }

    #[test]
    fn the_hedge_ratio_is_how_much_of_the_exposure_is_covered() {
        let out = from_json(&asked()).unwrap();
        assert_eq!(out["exposure_summary"]["hedge_ratio"], "0.2500");
        assert_eq!(out["exposure_summary"]["long_contracts"], 1);
        assert_eq!(out["exposure_summary"]["short_contracts"], 1);
        assert_eq!(out["exposure_summary"]["total_exposure"], "750000.00");
        assert_eq!(
            out["recommendations"][0],
            "Under-hedged position - consider adding forward contracts"
        );
        let mut asked = asked();
        asked["exposure_amount"] = Value::Null;
        asked["contracts"] = json!([]);
        let out = from_json(&asked).unwrap();
        assert!(out["exposure_summary"]["hedge_ratio"].is_null());
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn two_pairs_cannot_share_one_rate() {
        let mut asked = asked();
        asked["contracts"][1]["currency_pair"] = json!("EUR/ZWG");
        assert!(from_json(&asked).unwrap_err().contains("f2"));
        asked["contracts"][1]["currency_pair"] = json!("USD/ZWG");
        asked["contracts"][1]["years_to_delivery"] = json!("0");
        assert!(from_json(&asked).unwrap_err().contains("years_to_delivery"));
    }
}

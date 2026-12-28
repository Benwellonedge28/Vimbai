//! What to offer for a company, by rules of thumb.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, hundredths, not_below_zero, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

use crate::irr::{as_percentage, rate_of};

#[derive(Debug, Clone, Deserialize)]
struct MergerRequest {
    acquirer_id: String,
    target_id: String,
    acquirer_equity: Money,
    target_equity: Money,
    target_ebitda: Money,
    acquirer_revenue: Money,
    target_revenue: Money,
    synergies_ebitda: Money,
    acquirer_pe: Money,
    deal_premium: Money,
    transaction_costs: Money,
    integration_costs: Money,
    /// What the target is expected to be worth after one, two and three years.
    #[serde(default)]
    exit_values: Vec<Money>,
}

/// What a company could be bought for, and what that would do.
///
/// - the three values are parts of the target's equity: 1.1 times, once with the premium, and 0.9 times. They are proxies, and `basis`
///   says so. No cash flow was discounted and no other company was looked at. `POST /calc/business-valuation` does both;
/// - the offer is the one with the premium, and the costs of the deal come on top;
/// - a synergy is worth as many times its earnings as the offer is of the target's;
/// - `accretive_dilutive` compares the equity for each unit of revenue before and after. That is not a profit per share;
/// - the return for each year needs `exit_values`: what is paid now, with the integration, against what the target is worth then.
///   Until 2026-12-26 it was always 0.
pub fn value_from_json(payload: &Value) -> Result<Value, String> {
    let request: MergerRequest = read(payload)?;
    above_zero(&request.target_equity, "target_equity")?;
    not_below_zero(&request.deal_premium, "deal_premium")?;
    if request.exit_values.len() > 3 {
        return Err("exit_values has one value for each of three years at most".to_string());
    }
    let one = Money::from_i64(1);
    let equity = &request.target_equity;
    let offer = equity.times(&one.plus(&request.deal_premium)).round(2);
    let deal = offer.plus(&request.transaction_costs);
    let method = |value: &Money, weight: i64| json!({ "value": text(value, 2), "weight": text(&hundredths(weight), 2), "basis": "part_of_target_equity" });

    let positive = |of: &Money| *of > Money::zero();
    let times = ratio(&offer, &request.target_ebitda).filter(|_| positive(&request.target_ebitda));
    let synergy = times
        .as_ref()
        .map(|times| request.synergies_ebitda.times(times));
    let each =
        |equity: &Money, revenue: &Money| ratio(equity, revenue).filter(|_| positive(revenue));
    let before = each(&request.acquirer_equity, &request.acquirer_revenue);
    let after = each(
        &request.acquirer_equity.plus(equity),
        &request.acquirer_revenue.plus(&request.target_revenue),
    );
    let impact = after
        .zip(before)
        .map(|(after, before)| after.minus(&before));
    let accretive = impact.as_ref().map(|impact| {
        if positive(impact) {
            "Accretive"
        } else {
            "Dilutive"
        }
    });

    let paid = deal.plus(&request.integration_costs);
    let mut returns = serde_json::Map::new();
    let mut first = None;
    for year in 1..=3_usize {
        let shown = match request.exit_values.get(year - 1) {
            None => Value::Null,
            Some(value) => {
                let mut flows = vec![Money::zero(); year - 1];
                flows.push(value.clone());
                let rate = rate_of(&paid, &flows);
                let (shown, _) = as_percentage(&rate);
                first = first.or(rate.ok());
                shown
            }
        };
        returns.insert(format!("{year}yr"), shown);
    }

    let mut recommendations = Vec::new();
    if times
        .as_ref()
        .is_some_and(|times| *times < request.acquirer_pe.times(&hundredths(120)))
    {
        recommendations.push("Deal appears accretive - proceed with valuation");
    }
    if request.deal_premium > hundredths(40) {
        recommendations.push("High premium requested - ensure synergy case supports valuation");
    }
    if first.is_some_and(|rate| rate < hundredths(15)) {
        recommendations.push("Consider negotiating lower price to improve returns");
    }
    if request.integration_costs > deal.times(&hundredths(10)) {
        recommendations.push("Integration costs are significant - model full cost impact");
    }
    let missing: &[&str] = if request.exit_values.len() < 3 {
        &["exit_values"]
    } else {
        &[]
    };
    Ok(json!({
        "acquirer_id": request.acquirer_id,
        "target_id": request.target_id,
        "valuation_methods": {
            "dcf": method(&equity.times(&hundredths(110)), 40),
            "comparables": method(&offer, 40),
            "asset": method(&equity.times(&hundredths(90)), 20),
        },
        "recommended_offer_price": text(&offer, 2),
        "offer_premium": text_or_null(percent(&request.deal_premium, &one).as_ref(), 2),
        "total_deal_value": text(&deal, 2),
        "synergy_value": text_or_null(synergy.as_ref(), 2),
        "eps_impact": text_or_null(impact.as_ref(), 4),
        "eps_basis": "equity_for_each_unit_of_revenue",
        "accretive_dilutive": accretive,
        "irr_projections": returns,
        "missing_figures": missing,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({ "acquirer_id": "A", "target_id": "T", "acquirer_equity": 1000, "target_equity": 400, "target_ebitda": 50,
                "acquirer_revenue": 900, "target_revenue": 300, "synergies_ebitda": 20, "acquirer_pe": 18,
                "deal_premium": 0.25, "transaction_costs": 15, "integration_costs": 30 })
    }

    #[test]
    fn what_to_offer() {
        let out = value_from_json(&asked()).unwrap();
        let value = |name: &str| out["valuation_methods"][name]["value"].clone();
        assert_eq!(
            (value("dcf"), value("comparables"), value("asset")),
            (json!("440.00"), json!("500.00"), json!("360.00"))
        );
        assert_eq!(
            out["valuation_methods"]["dcf"]["basis"],
            "part_of_target_equity"
        );
        assert_eq!(out["recommended_offer_price"], "500.00");
        assert_eq!(out["offer_premium"], "25.00");
        assert_eq!(out["total_deal_value"], "515.00");
        assert_eq!(out["synergy_value"], "200.00");
        // 1400 / 1200 less 1000 / 900
        assert_eq!(out["eps_impact"], "0.0556");
        assert_eq!(out["accretive_dilutive"], "Accretive");
        assert_eq!(
            out["recommendations"],
            json!(["Deal appears accretive - proceed with valuation"])
        );
    }

    #[test]
    fn a_return_needs_to_know_what_the_target_will_be_worth() {
        let out = value_from_json(&asked()).unwrap();
        assert_eq!(
            out["irr_projections"],
            json!({ "1yr": null, "2yr": null, "3yr": null })
        );
        assert_eq!(out["missing_figures"], json!(["exit_values"]));
        let mut known = asked();
        // 545 is paid
        known["exit_values"] = json!(["599.5", "659.45", "545"]);
        let out = value_from_json(&known).unwrap();
        assert_eq!(
            out["irr_projections"],
            json!({ "1yr": "10.00", "2yr": "10.00", "3yr": "0.00" })
        );
        assert_eq!(
            out["recommendations"][1],
            "Consider negotiating lower price to improve returns"
        );
    }

    #[test]
    fn a_target_without_earnings_gives_no_multiple_and_no_praise() {
        let mut none = asked();
        none["target_ebitda"] = json!(0);
        none["acquirer_revenue"] = json!(0);
        none["deal_premium"] = json!(0.5);
        none["integration_costs"] = json!(100);
        let out = value_from_json(&none).unwrap();
        assert!(
            out["synergy_value"].is_null()
                && out["eps_impact"].is_null()
                && out["accretive_dilutive"].is_null()
        );
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_large_target_keeps_its_cents_and_a_wrong_one_is_refused() {
        let mut large = asked();
        large["target_equity"] = json!("123456789012345678901.21");
        large["deal_premium"] = json!(0.1);
        assert_eq!(
            value_from_json(&large).unwrap()["total_deal_value"],
            "135802467913580246806.33"
        );
        for value in ["not money", "0"] {
            large["target_equity"] = json!(value);
            assert!(value_from_json(&large).is_err());
        }
    }
}

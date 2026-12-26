//! How a purchase of a company can be paid for with borrowed and own money.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, hundredths, not_below_zero, percent, ratio, read, text,
    text_or_null,
};
use vimbai_common::Money;

fn three_hundredths() -> Money {
    hundredths(3)
}

#[derive(Debug, Clone, Deserialize)]
struct Deal {
    #[serde(default)]
    deal_id: String,
    deal_value: Money,
    acquirer_equity: Option<Money>,
    acquirer_debt_capacity: Money,
    target_leverage: Money,
    interest_rate: Money,
    equity_cost: Money,
    /// What the second loan costs above the first.
    #[serde(default = "three_hundredths")]
    mezzanine_margin: Money,
    tax_rate: Option<Money>,
    target_ebitda: Option<Money>,
}

/// One way to pay: so much borrowed, the rest own money.
struct Way {
    senior: Money,
    mezzanine: Money,
    debt: Money,
    equity: Money,
    interest: Money,
}

impl Deal {
    /// The first loan takes 60 parts and the second 25, so together they are all of the debt.
    fn way(&self, debt: &Money) -> Way {
        let mut parts = debt
            .allocate(&[Money::from_i64(60), Money::from_i64(25)], 2)
            .into_iter();
        let senior = parts.next().unwrap_or_default();
        let mezzanine = parts.next().unwrap_or_default();
        let dearer = self.interest_rate.plus(&self.mezzanine_margin);
        Way {
            debt: senior.plus(&mezzanine),
            equity: self.deal_value.minus(&senior).minus(&mezzanine),
            interest: senior
                .times(&self.interest_rate)
                .plus(&mezzanine.times(&dearer)),
            senior,
            mezzanine,
        }
    }

    fn after_tax(&self, interest: &Money) -> Option<Money> {
        self.tax_rate
            .as_ref()
            .map(|tax| interest.times(&Money::from_i64(1).minus(tax)))
    }

    /// What all the money costs, in hundredths of it.
    fn cost(&self, way: &Way) -> Option<Money> {
        let owners = way.equity.times(&self.equity_cost);
        percent(
            &self.after_tax(&way.interest)?.plus(&owners),
            &self.deal_value,
        )
    }

    fn part(&self, of: &Money) -> Value {
        text_or_null(percent(of, &self.deal_value).as_ref(), 2)
    }

    fn option(&self, name: &str, way: &Way) -> Value {
        let covered = self
            .target_ebitda
            .as_ref()
            .and_then(|earned| ratio(earned, &way.interest));
        json!({
            "option": name,
            "debt": text(&way.debt, 2),
            "equity": text(&way.equity, 2),
            "debt_percentage": self.part(&way.debt),
            "equity_percentage": self.part(&way.equity),
            "interest_expense": text(&way.interest, 2),
            "wacc": text_or_null(self.cost(way).as_ref(), 2),
            "interest_coverage": text_or_null(covered.as_ref(), 2),
        })
    }
}

/// A way to pay for a purchase, next to one with less and one with more debt.
///
/// - the debt is what the leverage aimed at allows, and never more than the buyer can borrow. The rest is own money;
/// - every percentage is of the price of the deal, and the three lines come to all of it. Until 2026-12-26 15 parts of the debt were
///   in no line, and the own money was always called 15%;
/// - the second loan costs 0.03 more than the first unless `mezzanine_margin` says otherwise, and the interest counts it;
/// - what the money costs needs `tax_rate`, and how often the interest is earned needs `target_ebitda`. Both were made up before;
/// - `equity_shortfall` is what the buyer lacks of the own money.
pub fn structure_from_json(payload: &Value) -> Result<Value, String> {
    let deal: Deal = read(payload)?;
    above_zero(&deal.deal_value, "deal_value")?;
    not_below_zero(&deal.acquirer_debt_capacity, "acquirer_debt_capacity")?;
    not_below_zero(&deal.interest_rate, "interest_rate")?;
    not_below_zero(&deal.mezzanine_margin, "mezzanine_margin")?;
    from_zero_to(&deal.target_leverage, 1, "target_leverage")?;
    if let Some(tax) = &deal.tax_rate {
        from_zero_to(tax, 1, "tax_rate")?;
    }
    let price = &deal.deal_value;
    let chosen = deal.way(
        &price
            .times(&deal.target_leverage)
            .min(deal.acquirer_debt_capacity.clone()),
    );
    let less = deal.way(&price.times(&hundredths(40)));
    let more = deal.way(&price.times(&hundredths(70)));
    let shortfall = deal
        .acquirer_equity
        .as_ref()
        .map(|has| chosen.equity.minus(has).max_zero());
    let cost = deal.cost(&chosen);

    let mut recommendations = Vec::new();
    if shortfall.as_ref().is_some_and(|short| !short.is_zero()) {
        recommendations.push("The acquirer's own money does not cover the equity part - find more equity or a lower price");
    }
    if chosen.equity > price.times(&hundredths(60)) {
        recommendations
            .push("High equity contribution - consider taking more debt to optimize returns");
    }
    if cost
        .as_ref()
        .is_some_and(|cost| *cost > deal.equity_cost.times(&Money::from_i64(100)))
    {
        recommendations.push("Debt costs more than equity here - consider lower leverage");
    }
    if chosen.interest > price.times(&hundredths(15)) {
        recommendations.push("Interest burden is significant - model stress scenarios");
    }
    let missing = [
        ("acquirer_equity", deal.acquirer_equity.is_none()),
        ("tax_rate", deal.tax_rate.is_none()),
        ("target_ebitda", deal.target_ebitda.is_none()),
    ];
    let missing: Vec<&str> = missing
        .iter()
        .filter(|(_, none)| *none)
        .map(|(name, _)| *name)
        .collect();
    let tranche = |kind: &str, amount: &Money, rate: &Money, term: i64| json!({ "type": kind, "amount": text(amount, 2), "rate": as_sent(rate), "term": term, "percentage": deal.part(amount) });
    Ok(json!({
        "deal_id": deal.deal_id,
        "optimal_structure": {
            "tranches": [
                tranche("Senior Debt", &chosen.senior, &deal.interest_rate, 5),
                tranche("Mezzanine", &chosen.mezzanine, &deal.interest_rate.plus(&deal.mezzanine_margin), 7),
                tranche("Equity", &chosen.equity, &deal.equity_cost, 0),
            ],
            "total_debt": text(&chosen.debt, 2),
            "total_equity": text(&chosen.equity, 2),
            "equity_shortfall": text_or_null(shortfall.as_ref(), 2),
        },
        "financing_options": [
            deal.option("less debt", &less),
            deal.option("chosen", &chosen),
            deal.option("more debt", &more),
        ],
        "leverage_analysis": {
            "total_leverage": text(&chosen.debt.over(price), 4),
            "interest_expense": text(&chosen.interest, 2),
            "after_tax_cost": text_or_null(deal.after_tax(&chosen.interest).as_ref(), 2),
        },
        "cost_of_capital": text_or_null(cost.as_ref(), 2),
        "missing_figures": missing,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deal() -> Value {
        json!({ "deal_id": "d1", "deal_value": 1000, "acquirer_equity": 700, "acquirer_debt_capacity": 340,
                "target_leverage": 0.5, "interest_rate": 0.08, "equity_cost": 0.12, "tax_rate": 0.25, "target_ebitda": 200 })
    }

    fn with(name: &str, value: Value) -> Value {
        let mut deal = deal();
        deal[name] = value;
        structure_from_json(&deal).unwrap()
    }

    #[test]
    fn every_part_is_of_the_price_and_together_they_are_all_of_it() {
        let out = structure_from_json(&deal()).unwrap();
        let line = |at: usize| {
            let line = &out["optimal_structure"]["tranches"][at];
            (
                line["amount"].clone(),
                line["percentage"].clone(),
                line["rate"].clone(),
            )
        };
        assert_eq!(line(0), (json!("240.00"), json!("24.00"), json!("0.08")));
        assert_eq!(line(1), (json!("100.00"), json!("10.00"), json!("0.11")));
        assert_eq!(line(2), (json!("660.00"), json!("66.00"), json!("0.12")));
        assert_eq!(out["optimal_structure"]["equity_shortfall"], "0.00");
        // 19.20 + 11.00
        assert_eq!(out["leverage_analysis"]["interest_expense"], "30.20");
        assert_eq!(out["leverage_analysis"]["after_tax_cost"], "22.65");
        // 22.65 + 79.20 of 1000, and a half goes to the even cent
        assert_eq!(out["cost_of_capital"], "10.18");
        assert_eq!(out["financing_options"][1]["wacc"], out["cost_of_capital"]);
        assert_eq!(out["financing_options"][1]["interest_coverage"], "6.62");
        assert_eq!(out["financing_options"][0]["debt_percentage"], "40.00");
        assert_eq!(out["financing_options"][2]["equity"], "300.00");
    }

    #[test]
    fn a_debt_that_does_not_split_evenly_loses_no_cent() {
        let out = with("acquirer_debt_capacity", json!(100));
        assert_eq!(out["optimal_structure"]["tranches"][0]["amount"], "70.59");
        assert_eq!(out["optimal_structure"]["tranches"][1]["amount"], "29.41");
        assert_eq!(out["optimal_structure"]["total_equity"], "900.00");
    }

    #[test]
    fn what_nobody_sent_is_named_and_not_made_up() {
        let mut none = deal();
        for name in ["acquirer_equity", "tax_rate", "target_ebitda"] {
            none[name] = Value::Null;
        }
        let out = structure_from_json(&none).unwrap();
        assert!(out["cost_of_capital"].is_null());
        assert!(out["financing_options"][0]["interest_coverage"].is_null());
        assert!(out["optimal_structure"]["equity_shortfall"].is_null());
        assert_eq!(
            out["missing_figures"],
            json!(["acquirer_equity", "tax_rate", "target_ebitda"])
        );
    }

    #[test]
    fn what_to_look_at() {
        assert_eq!(
            with("acquirer_equity", json!(600))["optimal_structure"]["equity_shortfall"],
            "60.00"
        );
        assert_eq!(
            with("acquirer_equity", json!(600))["recommendations"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let dear = with("interest_rate", json!(0.5));
        let dear = dear["recommendations"].as_array().unwrap();
        assert!(dear
            .iter()
            .any(|one| one.as_str().unwrap().starts_with("Debt costs more")));
        assert!(dear
            .iter()
            .any(|one| one.as_str().unwrap().starts_with("Interest burden")));
        let nothing = with("acquirer_debt_capacity", json!(0));
        assert_eq!(nothing["cost_of_capital"], "12.00");
        assert!(nothing["financing_options"][1]["interest_coverage"].is_null());
    }

    #[test]
    fn a_deal_that_cannot_be_is_refused() {
        for (name, value) in [
            ("deal_value", "0"),
            ("target_leverage", "1.5"),
            ("tax_rate", "25"),
            ("interest_rate", "-1"),
        ] {
            let mut wrong = deal();
            wrong[name] = json!(value);
            assert!(structure_from_json(&wrong).unwrap_err().starts_with(name));
        }
    }
}

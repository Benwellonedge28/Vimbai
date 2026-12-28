//! Building contracts: how far each one is, what may be counted as revenue, and what has to be set aside for a loss.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Contract {
    #[serde(default)]
    id: String,
    contract_value: Money,
    costs_incurred: Money,
    /// What the whole work will cost, with what was spent already.
    #[serde(default)]
    estimated_total_costs: Option<Money>,
    #[serde(default)]
    completed: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    contracts: Vec<Contract>,
}

/// By IFRS 15.
///
/// - the progress is the part of all the costs that was spent already, and the revenue is that part of the price;
/// - a contract without an estimate of its costs cannot be measured. Its revenue is what it has cost so far, up to the
///   price, and it shows no profit (paragraph 45). One that is finished has cost what it has cost;
/// - the whole loss that is expected is set aside at once, and then no loss is shown besides;
/// - an estimate below what was spent already is refused, because it is out of date.
///
/// Until 2026-12-26 a contract without an estimate was taken as finished, with all its revenue and profit.
pub fn from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let mut lines = Vec::new();
    let (mut revenues, mut provisions) = (Money::zero(), Money::zero());
    for contract in &request.contracts {
        let (price, spent) = (&contract.contract_value, &contract.costs_incurred);
        let all = match &contract.estimated_total_costs {
            None if contract.completed => Some(spent),
            sent => sent.as_ref(),
        };
        if price.is_negative() || spent.is_negative() || all.is_some_and(|all| all < spent) {
            return Err(format!(
                "contract {}: an amount is below zero, or estimated_total_costs is below costs_incurred",
                contract.id
            ));
        }
        let none = Money::zero();
        let revenue = match all {
            Some(all) => ratio(&price.times(spent), all).unwrap_or_else(Money::zero),
            None if spent < price => spent.clone(),
            None => price.clone(),
        };
        let expected = all.map(|all| price.minus(all));
        let provision = expected
            .as_ref()
            .map_or(none, |profit| profit.negate().max_zero());
        lines.push(json!({
            "contract_id": contract.id,
            "contract_value": text(price, 2),
            "costs_incurred": text(spent, 2),
            "estimated_total_costs": text_or_null(all, 2),
            "progress_percentage": text_or_null(all.and_then(|all| percent(spent, all)).as_ref(), 2),
            "revenue_to_date": text(&revenue, 2),
            "recognized_profit": text(&revenue.minus(spent).max_zero(), 2),
            "expected_profit": text_or_null(expected.as_ref(), 2),
            "provision_for_losses": text(&provision, 2),
        }));
        revenues = revenues.plus(&revenue);
        provisions = provisions.plus(&provision);
    }
    let all = &request.contracts;
    let completed = all.iter().filter(|contract| contract.completed).count();
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "contract_analysis": lines,
        "total_contract_value": text(&Money::sum(all.iter().map(|one| &one.contract_value)), 2),
        "total_revenue_recognized": text(&revenues, 2),
        "total_provision_for_losses": text(&provisions, 2),
        "completed_contracts": completed,
        "ongoing_contracts": all.len() - completed,
        "recommendations": [
            "Review cost estimates for contracts with low progress",
            "Recognize losses immediately when identified",
            "Ensure percentage of completion calculations are accurate",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(contract: Value) -> Result<Value, String> {
        from_json(&json!({ "company_id": "C1", "contracts": [contract] }))
    }

    #[test]
    fn revenue_follows_the_costs_and_a_loss_is_set_aside_whole() {
        let out = from_json(&json!({
            "company_id": "C1", "period": "2026-10",
            "contracts": [
                { "id": "K1", "contract_value": 1000, "costs_incurred": 300, "estimated_total_costs": 750 },
                { "id": "K2", "contract_value": 500, "costs_incurred": 600, "estimated_total_costs": 650,
                  "completed": true },
            ],
        }))
        .unwrap();
        let [good, bad] = [&out["contract_analysis"][0], &out["contract_analysis"][1]];
        assert_eq!(good["progress_percentage"], "40.00");
        assert_eq!(good["revenue_to_date"], "400.00");
        assert_eq!(good["recognized_profit"], "100.00");
        assert_eq!(bad["revenue_to_date"], "461.54");
        assert_eq!(bad["recognized_profit"], "0.00");
        assert_eq!(bad["provision_for_losses"], "150.00");
        assert_eq!(out["total_revenue_recognized"], "861.54");
        assert_eq!(
            (&out["completed_contracts"], &out["ongoing_contracts"]),
            (&json!(1), &json!(1))
        );
    }

    #[test]
    fn without_an_estimate_there_is_no_progress_and_no_profit() {
        let mut contract = json!({ "id": "K3", "contract_value": 200, "costs_incurred": 50 });
        let out = asked(contract.clone()).unwrap();
        let line = &out["contract_analysis"][0];
        assert!(line["progress_percentage"].is_null() && line["expected_profit"].is_null());
        assert_eq!(line["revenue_to_date"], "50.00");
        assert_eq!(line["recognized_profit"], "0.00");
        contract["completed"] = json!(true);
        let line = &asked(contract).unwrap()["contract_analysis"][0];
        assert_eq!(line["progress_percentage"], "100.00");
        assert_eq!(line["recognized_profit"], "150.00");
    }

    #[test]
    fn an_estimate_below_what_was_spent_is_refused() {
        let old = json!({ "id": "K4", "contract_value": 200, "costs_incurred": 90, "estimated_total_costs": 80 });
        assert!(asked(old).unwrap_err().contains("K4"));
    }
}

#![forbid(unsafe_code)]
//! Zero-based budgeting with priority funding, ported from
//! zero-based-budget-service `/prepare`.
//! Mandatory items score 100, discretionary 50; sorted descending and
//! funded while budget remains.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{figure, percent_of, text};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseItem {
    pub item_id: String,
    pub description: String,
    pub department: String,
    pub requested_amount: Money,
    #[serde(default)]
    pub justification: String,
    pub mandatory: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrioritizedItem {
    pub item_id: String,
    pub description: String,
    pub department: String,
    #[serde(serialize_with = "two_places")]
    pub requested_amount: Money,
    pub priority_score: Money,
    pub funded: bool,
    #[serde(serialize_with = "two_places")]
    pub funded_amount: Money,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZeroBasedRequest {
    pub company_id: String,
    pub budget_year: String,
    pub total_available: Money,
    pub expense_items: Vec<ExpenseItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZeroBasedResult {
    pub company_id: String,
    pub budget_year: String,
    #[serde(serialize_with = "two_places")]
    pub total_available: Money,
    #[serde(serialize_with = "two_places")]
    pub total_requested: Money,
    pub funded_items: Vec<PrioritizedItem>,
    pub unfunded_items: Vec<PrioritizedItem>,
    /// % of items (not value) funded.
    #[serde(serialize_with = "two_places")]
    pub funding_coverage: Money,
}

/// Zero-based budget (zero-based-budget-service `/prepare`).
pub fn prepare_zero_based_budget(req: &ZeroBasedRequest) -> ZeroBasedResult {
    let mut prioritized: Vec<PrioritizedItem> = req
        .expense_items
        .iter()
        .map(|item| PrioritizedItem {
            item_id: item.item_id.clone(),
            description: item.description.clone(),
            department: item.department.clone(),
            requested_amount: item.requested_amount.clone(),
            priority_score: Money::from_i64(if item.mandatory { 100 } else { 50 }),
            funded: false,
            funded_amount: Money::zero(),
        })
        .collect();
    // Stable descending sort (Python's sort on priority_score, reverse)
    prioritized.sort_by(|a, b| b.priority_score.cmp(&a.priority_score));

    let mut remaining = req.total_available.clone();
    let mut funded = Vec::new();
    let mut unfunded = Vec::new();
    for mut item in prioritized {
        if item.requested_amount <= remaining {
            item.funded = true;
            item.funded_amount = item.requested_amount.clone();
            remaining = remaining.minus(&item.requested_amount);
            funded.push(item);
        } else {
            unfunded.push(item);
        }
    }
    ZeroBasedResult {
        company_id: req.company_id.clone(),
        budget_year: req.budget_year.clone(),
        total_available: req.total_available.clone(),
        total_requested: Money::sum(req.expense_items.iter().map(|i| &i.requested_amount)),
        funding_coverage: percent_of(
            &Money::from_u64(funded.len() as u64),
            &Money::from_u64(req.expense_items.len() as u64),
        ),
        funded_items: funded,
        unfunded_items: unfunded,
    }
}

/// `zero-based-budget-service /prepare`.
///
/// `funding_coverage` is part of the service's answer, so it is passed through untouched.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let rows = payload.get("expense_items").and_then(Value::as_array);
    let items = rows.into_iter().flatten().map(|item| {
        let mandatory = item.get("mandatory").and_then(Value::as_bool);
        Ok(ExpenseItem {
            item_id: text(item, "item_id"),
            description: text(item, "description"),
            department: text(item, "department"),
            requested_amount: figure(item, "requested_amount")?,
            justification: text(item, "justification"),
            mandatory: mandatory.unwrap_or(false),
        })
    });
    let request = ZeroBasedRequest {
        company_id: text(payload, "company_id"),
        budget_year: text(payload, "budget_year"),
        total_available: figure(payload, "total_available")?,
        expense_items: items.collect::<Result<_, String>>()?,
    };
    serde_json::to_value(prepare_zero_based_budget(&request))
        .map_err(|error| format!("could not serialise: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn item(id: &str, amount: Money, mandatory: bool) -> ExpenseItem {
        ExpenseItem {
            item_id: id.into(),
            description: format!("Item {id}"),
            department: "ops".into(),
            requested_amount: amount,
            justification: String::new(),
            mandatory,
        }
    }

    #[test]
    fn mandatory_first() {
        let req = ZeroBasedRequest {
            company_id: "c1".into(),
            budget_year: "2027".into(),
            total_available: m("1500"),
            expense_items: vec![
                item("a", m("600"), false),
                item("b", m("800"), true),
                item("c", m("900"), true),
            ],
        };
        let r = prepare_zero_based_budget(&req);
        // Order: b (800, mandatory), c (900, mandatory), a (600, discretionary).
        // b funded (700 left); c does not fit; a then fits (100 left).
        assert_eq!(r.funded_items[0].item_id, "b");
        assert_eq!(r.funded_items[0].priority_score, m("100"));
        assert_eq!(r.funded_items[1].item_id, "a");
        assert_eq!(r.funded_items[1].priority_score, m("50"));
        assert_eq!(r.funded_items[1].funded_amount, m("600"));
        assert_eq!(r.unfunded_items.len(), 1);
        assert_eq!(r.unfunded_items[0].item_id, "c");
        assert!(!r.unfunded_items[0].funded);
        assert_eq!(r.total_requested, m("2300"));
        // coverage is % of ITEMS funded, not value
        assert_eq!(r.funding_coverage.round(2), m("66.67"));
    }

    #[test]
    fn empty_request() {
        let req = ZeroBasedRequest {
            company_id: "c1".into(),
            budget_year: "2027".into(),
            total_available: m("1000"),
            expense_items: vec![],
        };
        let r = prepare_zero_based_budget(&req);
        assert_eq!(r.funding_coverage, m("0"));
        assert_eq!(r.total_requested, m("0"));
    }
}

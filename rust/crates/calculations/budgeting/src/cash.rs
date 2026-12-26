#![forbid(unsafe_code)]
//! Cash budget, ported from cash-budget-service `/prepare`.
//! 12 monthly periods; quarterly timing codes ("Q1".."Q4") determine
//! which months a receipt/payment lands in.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{figure, hundredths, text};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowItem {
    pub amount: Money,
    /// Timing marker; contains a quarterly code such as "Q1".
    pub timing: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashBudgetRequest {
    pub company_id: String,
    pub budget_period: String,
    pub opening_cash: Money,
    pub minimum_cash_balance: Money,
    #[serde(default)]
    pub expected_receipts: Vec<CashFlowItem>,
    #[serde(default)]
    pub expected_payments: Vec<CashFlowItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CashBudgetPeriod {
    pub period: String,
    #[serde(serialize_with = "two_places")]
    pub opening_balance: Money,
    #[serde(serialize_with = "two_places")]
    pub receipts: Money,
    #[serde(serialize_with = "two_places")]
    pub payments: Money,
    #[serde(serialize_with = "two_places")]
    pub closing_balance: Money,
    #[serde(serialize_with = "two_places")]
    pub financing: Money,
    #[serde(serialize_with = "two_places")]
    pub cumulative_cash: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct CashBudgetResult {
    pub company_id: String,
    pub budget_period: String,
    pub periods: Vec<CashBudgetPeriod>,
    #[serde(serialize_with = "two_places")]
    pub total_receipts: Money,
    #[serde(serialize_with = "two_places")]
    pub total_payments: Money,
    #[serde(serialize_with = "two_places")]
    pub net_cash_flow: Money,
    #[serde(serialize_with = "two_places")]
    pub minimum_cash_balance: Money,
    #[serde(serialize_with = "two_places")]
    pub peak_financing_required: Money,
    #[serde(serialize_with = "two_places")]
    pub total_financing_cost: Money,
}

/// Cash budget (cash-budget-service `/prepare`). Financing tops the
/// closing balance up to the minimum; `cumulative_cash` tracks raw flows
/// (unaffected by financing) and financing carries no interest
/// compounding — a flat 5% on the peak.
pub fn prepare_cash_budget(req: &CashBudgetRequest) -> CashBudgetResult {
    let mut periods = Vec::with_capacity(12);
    let mut opening = req.opening_cash.clone();
    let mut cumulative = req.opening_cash.clone();
    let mut peak_financing = Money::zero();

    for i in 1..=12 {
        let quarter = format!("Q{}", (i - 1) / 3 + 1);
        let due = |items: &[CashFlowItem]| {
            let due = items.iter().filter(|item| item.timing.contains(&quarter));
            Money::sum(due.map(|item| &item.amount))
        };
        let receipts = due(&req.expected_receipts);
        let payments = due(&req.expected_payments);
        let flow = receipts.minus(&payments);
        let before = opening.plus(&flow);
        // what has to be borrowed to keep the least cash allowed
        let financing = req.minimum_cash_balance.minus(&before).max_zero();
        let closing = before.plus(&financing);
        cumulative = cumulative.plus(&flow);
        if financing > peak_financing {
            peak_financing = financing.clone();
        }
        periods.push(CashBudgetPeriod {
            period: format!("Month {i}"),
            opening_balance: opening,
            receipts,
            payments,
            closing_balance: closing.clone(),
            financing,
            cumulative_cash: cumulative.clone(),
        });
        opening = closing;
    }
    let total_receipts = Money::sum(periods.iter().map(|period| &period.receipts));
    let total_payments = Money::sum(periods.iter().map(|period| &period.payments));

    CashBudgetResult {
        company_id: req.company_id.clone(),
        budget_period: req.budget_period.clone(),
        periods,
        net_cash_flow: total_receipts.minus(&total_payments),
        total_receipts,
        total_payments,
        minimum_cash_balance: req.minimum_cash_balance.clone(),
        total_financing_cost: peak_financing.times(&hundredths(5)),
        peak_financing_required: peak_financing,
    }
}

/// `cash-budget-service /prepare`.
///
/// Items arrive with id, category and description, but the service only ever reads amount and timing,
/// so those are all this takes.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let items = |key: &str| -> Result<Vec<CashFlowItem>, String> {
        let rows = payload.get(key).and_then(Value::as_array);
        let rows = rows.into_iter().flatten().map(|item| {
            Ok(CashFlowItem {
                amount: figure(item, "amount")?,
                timing: text(item, "timing"),
            })
        });
        rows.collect()
    };
    let request = CashBudgetRequest {
        company_id: text(payload, "company_id"),
        budget_period: text(payload, "budget_period"),
        opening_cash: figure(payload, "opening_cash")?,
        minimum_cash_balance: figure(payload, "minimum_cash_balance")?,
        expected_receipts: items("expected_receipts")?,
        expected_payments: items("expected_payments")?,
    };
    serde_json::to_value(prepare_cash_budget(&request))
        .map_err(|error| format!("could not serialise: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn req() -> CashBudgetRequest {
        CashBudgetRequest {
            company_id: "c1".into(),
            budget_period: "2027".into(),
            opening_cash: m("10000"),
            minimum_cash_balance: m("5000"),
            expected_receipts: vec![CashFlowItem {
                amount: m("20000"),
                timing: "Q1".into(),
            }],
            expected_payments: vec![CashFlowItem {
                amount: m("30000"),
                timing: "Q1".into(),
            }],
        }
    }

    #[test]
    fn twelve_months_with_financing() {
        let r = prepare_cash_budget(&req());
        assert_eq!(r.periods.len(), 12);
        // Month 1: 10000 + 20000 - 30000 = 0 -> below 5000 -> financing 5000
        assert_eq!(r.periods[0].closing_balance, m("5000"));
        assert_eq!(r.periods[0].financing, m("5000"));
        assert_eq!(r.periods[0].cumulative_cash, m("0"));
        // Month 2-3: no flows, opening 5000 stays
        // Python parity: a "Q1" item lands in months 1, 2 AND 3.
        assert_eq!(r.periods[1].opening_balance, m("5000"));
        assert_eq!(r.periods[1].closing_balance, m("5000"));
        assert_eq!(r.periods[1].financing, m("10000"));
        assert_eq!(r.total_receipts, m("60000"));
        assert_eq!(r.total_payments, m("90000"));
        assert_eq!(r.net_cash_flow, m("-30000"));
        assert_eq!(r.peak_financing_required, m("10000"));
        assert_eq!(r.total_financing_cost, m("500"));
    }

    #[test]
    fn quarterly_timing_codes() {
        let mut rq = req();
        rq.expected_receipts = vec![CashFlowItem {
            amount: m("1000"),
            timing: "Q4".into(),
        }];
        rq.expected_payments = vec![];
        let r = prepare_cash_budget(&rq);
        // Q4 = months 10, 11, 12
        assert_eq!(r.periods[8].receipts, m("0"));
        assert_eq!(r.periods[9].receipts, m("1000"));
        assert_eq!(r.periods[11].receipts, m("1000"));
    }

    #[test]
    fn no_items_no_financing() {
        let mut rq = req();
        rq.expected_receipts.clear();
        rq.expected_payments.clear();
        let r = prepare_cash_budget(&rq);
        assert_eq!(r.peak_financing_required, m("0"));
        assert_eq!(r.periods[0].closing_balance, m("10000"));
    }

    #[test]
    fn a_long_amount_keeps_its_cent_and_an_unreadable_one_is_refused() {
        let mut asked = serde_json::json!({
            "opening_cash": "123456789012345678901.55",
            "expected_receipts": [{"amount": "0.01", "timing": "Q1"}]
        });
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(
            out["periods"][0]["closing_balance"],
            "123456789012345678901.56"
        );
        asked["expected_receipts"][0]["amount"] = serde_json::json!("1O");
        assert!(prepare_from_json(&asked).unwrap_err().contains("amount"));
    }
}

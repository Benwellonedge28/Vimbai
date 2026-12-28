#![forbid(unsafe_code)]
//! Cash budget, ported from cash-budget-service `/prepare`.
//! 12 monthly periods; quarterly timing codes ("Q1".."Q4") say in which
//! quarter an amount falls, and it is spread evenly over the months of it.
//! Until 2026-12-26 each of those months counted the whole amount.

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

/// What falls in each of the twelve months. An amount is shared out to the cent, so the months add up to it again. One
/// without a quarter is refused, because nobody can tell when it falls.
fn by_month(list: &str, items: &[CashFlowItem]) -> Result<Vec<Money>, String> {
    let mut months = vec![Money::zero(); 12];
    for item in items {
        let due: Vec<usize> = (0..12)
            .filter(|month| item.timing.contains(&format!("Q{}", month / 3 + 1)))
            .collect();
        if due.is_empty() {
            return Err(format!(
                "{list}: the amount {} needs a quarter, Q1 to Q4, as its timing",
                item.amount.to_every_place()
            ));
        }
        let places = item.amount.as_decimal().fractional_digit_count().max(2);
        let even = vec![Money::from_i64(1); due.len()];
        for (month, part) in due.into_iter().zip(item.amount.allocate(&even, places)) {
            months[month] = months[month].plus(&part);
        }
    }
    Ok(months)
}

/// Cash budget (cash-budget-service `/prepare`). Financing tops the
/// closing balance up to the minimum; `cumulative_cash` tracks raw flows
/// (unaffected by financing) and financing carries no interest
/// compounding — a flat 5% on the peak.
///
/// What is borrowed in one month is still owed in the next, so the peak is all of it together. Until 2026-12-26 it was
/// the largest single month.
pub fn prepare_cash_budget(req: &CashBudgetRequest) -> Result<CashBudgetResult, String> {
    let mut periods = Vec::with_capacity(12);
    let mut opening = req.opening_cash.clone();
    let mut cumulative = req.opening_cash.clone();
    let mut borrowed = Money::zero();

    let receipts = by_month("expected_receipts", &req.expected_receipts)?;
    let payments = by_month("expected_payments", &req.expected_payments)?;
    for (i, (receipts, payments)) in receipts.into_iter().zip(payments).enumerate() {
        let flow = receipts.minus(&payments);
        let before = opening.plus(&flow);
        // what has to be borrowed to keep the least cash allowed
        let financing = req.minimum_cash_balance.minus(&before).max_zero();
        let closing = before.plus(&financing);
        cumulative = cumulative.plus(&flow);
        borrowed = borrowed.plus(&financing);
        periods.push(CashBudgetPeriod {
            period: format!("Month {}", i + 1),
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

    Ok(CashBudgetResult {
        company_id: req.company_id.clone(),
        budget_period: req.budget_period.clone(),
        periods,
        net_cash_flow: total_receipts.minus(&total_payments),
        total_receipts,
        total_payments,
        minimum_cash_balance: req.minimum_cash_balance.clone(),
        total_financing_cost: borrowed.times(&hundredths(5)),
        peak_financing_required: borrowed,
    })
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
        minimum_cash_balance: vimbai_common::figures::or_nothing(payload, "minimum_cash_balance")?,
        expected_receipts: items("expected_receipts")?,
        expected_payments: items("expected_payments")?,
    };
    serde_json::to_value(prepare_cash_budget(&request)?)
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
                amount: m("12000"),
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
        let r = prepare_cash_budget(&req()).unwrap();
        assert_eq!(r.periods.len(), 12);
        // month 1: 10000 + 4000 - 10000 = 4000, which is 1000 short of the least allowed
        assert_eq!(r.periods[0].financing, m("1000"));
        assert_eq!(r.periods[0].closing_balance, m("5000"));
        assert_eq!(r.periods[0].cumulative_cash, m("4000"));
        assert_eq!(r.periods[1].opening_balance, m("5000"));
        assert_eq!(r.periods[1].financing, m("6000"));
        assert_eq!(r.periods[1].closing_balance, m("5000"));
        assert_eq!(r.periods[3].financing, m("0"));
        assert_eq!(r.total_receipts, m("12000"));
        assert_eq!(r.total_payments, m("30000"));
        assert_eq!(r.net_cash_flow, m("-18000"));
        // 1000, 6000 and 6000 in the first three months, all still owed
        assert_eq!(r.peak_financing_required, m("13000"));
        assert_eq!(r.total_financing_cost, m("650"));
    }

    #[test]
    fn a_quarter_is_spread_evenly_over_its_months() {
        let mut rq = req();
        rq.expected_receipts = vec![CashFlowItem {
            amount: m("1000"),
            timing: "Q4".into(),
        }];
        rq.expected_payments = vec![];
        let r = prepare_cash_budget(&rq).unwrap();
        // Q4 = months 10, 11, 12
        assert_eq!(r.periods[8].receipts, m("0"));
        assert_eq!(r.periods[9].receipts, m("333.34"));
        assert_eq!(r.periods[10].receipts, m("333.33"));
        assert_eq!(r.periods[11].receipts, m("333.33"));
        assert_eq!(r.total_receipts, m("1000"));
    }

    #[test]
    fn an_amount_without_a_quarter_is_refused_by_name() {
        let mut rq = req();
        rq.expected_payments[0].timing = "March".into();
        let refused = prepare_cash_budget(&rq).unwrap_err();
        assert!(refused.contains("expected_payments") && refused.contains("30000.00"));
    }

    #[test]
    fn no_items_no_financing() {
        let mut rq = req();
        rq.expected_receipts.clear();
        rq.expected_payments.clear();
        let r = prepare_cash_budget(&rq).unwrap();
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

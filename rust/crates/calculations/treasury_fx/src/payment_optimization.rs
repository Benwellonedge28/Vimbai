//! Which invoices to pay early for the discount.
//!
//! A discount is worth taking when it earns more than the money costs. 10 off 1,000 for paying 30 days early earns 1% in 30
//! days, which is 12.17% in a year; when the money costs less than that, paying early is the better use of it.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, percent, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Payment {
    #[serde(default)]
    payment_id: String,
    amount: Money,
    #[serde(default)]
    due_date: String,
    /// What is taken off for paying early.
    #[serde(default)]
    discount_available: Money,
    /// How many days earlier it has to be paid.
    #[serde(default)]
    discount_days: i64,
}

impl Payment {
    /// What the discount earns in a year, in hundredths of what is paid. Nothing without a discount or without days.
    fn earns(&self) -> Option<Money> {
        if self.discount_days <= 0 || self.discount_available <= Money::zero() {
            return None;
        }
        let year = self.discount_available.times(&Money::from_i64(365));
        percent(
            &year,
            &self.amount.times(&Money::from_i64(self.discount_days)),
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    available_cash: Money,
    /// What money costs the company in a year, as a part of 1. 20% when it was not sent.
    #[serde(default)]
    cost_of_money: Option<Money>,
    #[serde(default)]
    payments: Vec<Payment>,
}

/// The discount that earns the most is taken first, for as long as there is cash. The answer keeps the order it was asked
/// in.
///
/// Until 2026-12-26 the rule was the other way round: a discount was taken when it earned less than 20% and left when it
/// earned more, and the same cash was used for every invoice.
pub fn evaluate(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let costs = request
        .cost_of_money
        .clone()
        .unwrap_or_else(|| hundredths(20));
    let costs = costs.times(&Money::from_i64(100));
    let payments = &request.payments;

    let mut best: Vec<(usize, Money)> = Vec::new();
    for (place, payment) in payments.iter().enumerate() {
        if payment.amount.is_negative() || payment.discount_available > payment.amount {
            return Err(format!(
                "payment {}: the amount is below zero or below its discount",
                payment.payment_id
            ));
        }
        best.extend(payment.earns().map(|earns| (place, earns)));
    }
    best.sort_by(|a, b| b.1.cmp(&a.1));
    let mut cash = request.available_cash.clone();
    let mut early = vec![false; payments.len()];
    for (place, earns) in &best {
        let paid = payments[*place]
            .amount
            .minus(&payments[*place].discount_available);
        if *earns > costs && paid <= cash {
            cash = cash.minus(&paid);
            early[*place] = true;
        }
    }

    let mut taken = Money::zero();
    let mut schedule = Vec::with_capacity(payments.len());
    for (payment, early) in payments.iter().zip(&early) {
        let saved = if *early {
            payment.discount_available.clone()
        } else {
            Money::zero()
        };
        taken = taken.plus(&saved);
        schedule.push(json!({
            "payment_id": payment.payment_id,
            "amount": text(&payment.amount, 2),
            "due_date": payment.due_date,
            "payment_date": if *early { "Early (discount)" } else { payment.due_date.as_str() },
            "action": if *early { "PAY_EARLY" } else { "PAY_NORMAL" },
            "discount_available": text(&payment.discount_available, 2),
            "savings": text(&saved, 2),
            "annualized_cost_pct": text_or_null(payment.earns().as_ref(), 2),
        }));
    }
    let available = Money::sum(payments.iter().map(|payment| &payment.discount_available));
    let total = Money::sum(payments.iter().map(|payment| &payment.amount));
    let used = percent(&taken, &available);

    let mut recommendations = Vec::new();
    if used
        .as_ref()
        .is_some_and(|used| *used < Money::from_i64(50))
    {
        recommendations
            .push("Low discount utilization - consider paying invoices early to capture discounts");
    }
    if request.available_cash < total.times(&hundredths(30)) {
        recommendations.push("Limited cash - prioritize high-value discounts");
    }
    Ok(json!({
        "company_id": request.company_id,
        "payment_schedule": schedule,
        "savings_analysis": {
            "total_payments": payments.len(),
            "total_amount": text(&total, 2),
            "discount_available": text(&available, 2),
            "discount_taken": text(&taken, 2),
            "discount_utilization": text_or_null(used.as_ref(), 2),
        },
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payment(id: &str, amount: &str, discount: &str, days: i64) -> Value {
        json!({
            "payment_id": id,
            "amount": amount,
            "due_date": "2026-03-31",
            "discount_available": discount,
            "discount_days": days,
        })
    }

    #[test]
    fn a_discount_that_earns_more_than_money_costs_is_taken() {
        let out = evaluate(&json!({
            "company_id": "c1",
            "available_cash": "1000000",
            "payments": [payment("rich", "1000", "100", 10), payment("poor", "50000", "10", 10)],
        }))
        .unwrap();
        let [rich, poor] = [&out["payment_schedule"][0], &out["payment_schedule"][1]];
        assert_eq!(rich["annualized_cost_pct"], "365.00");
        assert_eq!(rich["action"], "PAY_EARLY");
        assert_eq!(rich["savings"], "100.00");
        // 10 on 50,000 in ten days is 0.73% in a year: the money is better used elsewhere
        assert_eq!(poor["annualized_cost_pct"], "0.73");
        assert_eq!(poor["action"], "PAY_NORMAL");
        assert_eq!(poor["payment_date"], "2026-03-31");
        assert_eq!(out["savings_analysis"]["discount_taken"], "100.00");
        assert_eq!(out["savings_analysis"]["discount_utilization"], "90.91");
    }

    #[test]
    fn what_money_costs_can_be_sent() {
        let action = |costs: &str| {
            let out = evaluate(&json!({
                "available_cash": "1000", "cost_of_money": costs,
                "payments": [payment("p1", "1000", "10", 30)],
            }));
            out.unwrap()["payment_schedule"][0]["action"].clone()
        };
        // 12.17% in a year
        assert_eq!(action("0.12"), "PAY_EARLY");
        assert_eq!(action("0.13"), "PAY_NORMAL");
    }

    #[test]
    fn the_same_cash_is_used_once_and_for_the_best_discount() {
        let out = evaluate(&json!({
            "available_cash": "1000",
            "payments": [payment("good", "1000", "50", 10), payment("best", "1000", "100", 10)],
        }))
        .unwrap();
        assert_eq!(out["payment_schedule"][0]["action"], "PAY_NORMAL");
        assert_eq!(out["payment_schedule"][1]["action"], "PAY_EARLY");
    }

    #[test]
    fn a_discount_above_the_amount_is_refused() {
        let payments = [payment("odd", "10", "11", 5)];
        let why = evaluate(&json!({ "available_cash": "1", "payments": payments })).unwrap_err();
        assert!(why.contains("odd"));
    }

    #[test]
    fn a_portfolio_of_huge_invoices_totals_exactly() {
        let out = evaluate(&json!({
            "company_id": "c1",
            "available_cash": "1",
            "payments": [
                payment("p1", "123456789012345678901234.56", "0", 10),
                payment("p2", "1", "0", 10),
            ],
        }))
        .unwrap();
        assert_eq!(
            out["savings_analysis"]["total_amount"],
            "123456789012345678901235.56"
        );
    }

    #[test]
    fn no_payments_is_no_division() {
        let out = evaluate(&json!({
            "company_id": "c1",
            "available_cash": "0",
            "payments": [],
        }))
        .unwrap();
        assert!(out["savings_analysis"]["discount_utilization"].is_null());
        assert_eq!(out["savings_analysis"]["total_payments"], 0);
    }
}

//! The movements and the cash of a treasury desk.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
pub struct TreasuryTransaction {
    #[serde(default)]
    pub transaction_id: String,
    /// `inflow` or `outflow`. Another word is refused.
    pub transaction_type: String,
    pub amount: Money,
    /// `completed`, `pending` or `failed`.
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TreasuryOperationsRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub transactions: Vec<TreasuryTransaction>,
    #[serde(default)]
    pub bank_balances: BTreeMap<String, Money>,
    /// `max_single`, the most one outflow may be, is the only limit that can be checked here.
    #[serde(default)]
    pub treasury_policy_limits: BTreeMap<String, Money>,
}

/// - a failed transaction moved no money, so it is counted and not added up;
/// - more than 5% failed, or more than 20 pending, gives an alert;
/// - `compliance_rate` is the part of the outflows that is within `max_single`. Without that limit, or without an outflow,
///   it is null;
/// - below 1,000,000 of cash there is advice to add some.
///
/// Until 2026-12-26 a failed transaction changed the totals, a word that was neither inflow nor outflow was skipped, and
/// the compliance rate was always 0.95.
pub fn analyze_treasury_operations(req: &TreasuryOperationsRequest) -> Result<Value, String> {
    let with = |status: &str| {
        let same = |movement: &&TreasuryTransaction| movement.status == status;
        req.transactions.iter().filter(same).count()
    };
    let (pending, failed) = (with("pending"), with("failed"));
    let mut inflows = Money::zero();
    let mut outflows = Vec::new();
    for movement in &req.transactions {
        match movement.transaction_type.as_str() {
            "inflow" | "outflow" if movement.status == "failed" => {}
            "inflow" => inflows = inflows.plus(&movement.amount),
            "outflow" => outflows.push(&movement.amount),
            other => {
                return Err(format!(
                    "transaction {}: transaction_type {other:?} must be inflow or outflow",
                    movement.transaction_id
                ))
            }
        }
    }
    let paid = Money::sum(outflows.iter().copied());
    let cash = Money::sum(req.bank_balances.values());
    let count = |of: usize| Money::from_u64(of as u64);
    let within = req
        .treasury_policy_limits
        .get("max_single")
        .and_then(|most| {
            let kept = outflows.iter().filter(|amount| **amount <= most).count();
            ratio(&count(kept), &count(outflows.len()))
        });

    let mut alerts = Vec::new();
    if count(failed) > count(req.transactions.len()).times(&hundredths(5)) {
        alerts.push(format!("High failure rate: {failed} failed transactions"));
    }
    if pending > 20 {
        alerts.push(format!("Many pending transactions: {pending}"));
    }
    if let Some(rate) = &within {
        if *rate < Money::from_i64(1) {
            alerts.push("Payments above the policy limit max_single".to_string());
        }
    }
    let mut recommendations = Vec::new();
    if cash < Money::from_i64(1_000_000) {
        recommendations.push("Cash position is low - ensure adequate liquidity");
    }
    if failed > 0 {
        recommendations.push("Review failed transactions and resolve issues");
    }
    let largest = req.bank_balances.values().max();
    Ok(json!({
        "company_id": req.company_id,
        "total_cash": text(&cash, 2),
        "transactions_summary": {
            "total_transactions": req.transactions.len(),
            "total_inflows": text(&inflows, 2),
            "total_outflows": text(&paid, 2),
            "net_flow": text(&inflows.minus(&paid), 2),
            "pending": pending,
            "failed": failed,
        },
        "policy_compliance": {
            "limits_defined": req.treasury_policy_limits.len(),
            "compliance_rate": text_or_null(within.as_ref(), 4),
        },
        "bank_balance_summary": {
            "total_cash": text(&cash, 2),
            "bank_count": req.bank_balances.len(),
            "largest_balance": text_or_null(largest, 2),
        },
        "alerts": alerts,
        "recommendations": recommendations,
    }))
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    analyze_treasury_operations(&read(payload)?)
}

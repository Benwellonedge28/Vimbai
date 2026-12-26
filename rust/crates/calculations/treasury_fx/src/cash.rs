//! Cash management: where to put cash that is not needed, a bank reconciliation, and how well the bills are covered.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::dates::date_after;
use vimbai_common::Money;

use crate::{hundredths, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
pub struct InvestmentOption {
    pub name: String,
    /// The least that can be put in. Zero when it was not sent.
    #[serde(default)]
    pub min_investment: Money,
    /// The yield of a year as a part of 1.
    pub yield_rate: Money,
    pub maturity_days: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CashOptimizationRequest {
    #[serde(default)]
    pub company_id: String,
    pub current_cash: Money,
    pub target_cash_balance: Money,
    #[serde(default)]
    pub investment_options: Vec<InvestmentOption>,
    /// The day the money is put in, `YYYY-MM-DD`.
    pub as_of: String,
}

/// What to do with the cash above the target.
///
/// The best yield goes first. One instrument never gets more than 30% of what is spare, nor more than what is left, and it
/// is passed over when that is less than its minimum. The expected yield is that of the plan, each part counting for its
/// size.
///
/// Until 2026-12-26 the minimum was used as a maximum, the parts together could be more than there was, and the expected
/// yield was always 4.5%. `risk_tolerance` is accepted and not used, as before.
pub fn optimize_cash_flow(req: &CashOptimizationRequest) -> Result<Value, String> {
    let spare = req.current_cash.minus(&req.target_cash_balance).max_zero();
    let most = spare.percentage(&hundredths(30), 2);
    let mut options: Vec<_> = req.investment_options.iter().collect();
    options.sort_by(|a, b| b.yield_rate.cmp(&a.yield_rate));

    let mut left = spare.clone();
    let mut earned = Money::zero();
    let mut chosen = Vec::new();
    let mut schedule = Vec::new();
    for option in options {
        let amount = if most < left { &most } else { &left }.clone();
        if amount.is_zero() || amount < option.min_investment {
            continue;
        }
        let ends = date_after(&req.as_of, option.maturity_days)
            .ok_or_else(|| format!("as_of: {} is not a date", req.as_of))?;
        left = left.minus(&amount);
        earned = earned.plus(&amount.times(&option.yield_rate));
        schedule.push(json!({ "date": ends, "amount": text(&amount, 2) }));
        chosen.push(json!({
            "instrument": option.name,
            "amount": text(&amount, 2),
            "yield_rate": option.yield_rate,
            "maturity_days": option.maturity_days,
        }));
    }
    Ok(json!({
        "company_id": req.company_id,
        "current_cash": text(&req.current_cash, 2),
        "target_cash": text(&req.target_cash_balance, 2),
        "excess_cash": text(&spare, 2),
        "not_invested": text(&left, 2),
        "recommended_investments": chosen,
        "expected_yield": text_or_null(ratio(&earned, &spare.minus(&left)).as_ref(), 4),
        "maturity_schedule": schedule,
    }))
}

pub fn optimize_from_json(payload: &Value) -> Result<Value, String> {
    optimize_cash_flow(&read(payload)?)
}

#[derive(Debug, Clone, Deserialize)]
pub struct OutstandingItem {
    pub reference: String,
    pub amount: Money,
    #[serde(default)]
    pub date: String,
}

/// Something the bank did that the books do not have yet: interest is above zero, a charge below.
#[derive(Debug, Clone, Deserialize)]
pub struct BookAdjustment {
    pub description: String,
    pub amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BankReconciliationRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub bank_account_id: String,
    #[serde(default)]
    pub statement_date: String,
    pub book_balance: Money,
    /// The balance on the statement.
    pub bank_balance: Money,
    /// Paid in the books, not yet by the bank.
    #[serde(default)]
    pub outstanding_checks: Vec<OutstandingItem>,
    /// Received in the books, not yet at the bank.
    #[serde(default)]
    pub deposits_in_transit: Vec<OutstandingItem>,
    #[serde(default)]
    pub book_adjustments: Vec<BookAdjustment>,
}

/// The books and the bank, each corrected for what the other already knows. They agree when nothing at all is left between
/// them.
///
/// Until 2026-12-26 the statement was not asked for: the bank balance was the book balance plus 500, and every company had
/// the same two cheques and one deposit.
pub fn reconcile_bank(req: &BankReconciliationRequest) -> Value {
    let list = |items: &[OutstandingItem]| -> Vec<Value> {
        let line = |item: &OutstandingItem| json!({ "reference": item.reference, "amount": text(&item.amount, 2), "date": item.date });
        items.iter().map(line).collect()
    };
    let checks = Money::sum(req.outstanding_checks.iter().map(|item| &item.amount));
    let deposits = Money::sum(req.deposits_in_transit.iter().map(|item| &item.amount));
    let adjustments = Money::sum(req.book_adjustments.iter().map(|item| &item.amount));
    let books = req.book_balance.plus(&adjustments);
    let bank = req.bank_balance.minus(&checks).plus(&deposits);
    let difference = bank.minus(&books);
    let differences: Vec<Value> = req
        .book_adjustments
        .iter()
        .map(|item| json!({ "description": item.description, "amount": text(&item.amount, 2) }))
        .collect();
    json!({
        "company_id": req.company_id,
        "bank_account_id": req.bank_account_id,
        "statement_date": req.statement_date,
        "book_balance": text(&req.book_balance, 2),
        "bank_balance": text(&req.bank_balance, 2),
        "adjusted_book_balance": text(&books, 2),
        "adjusted_bank_balance": text(&bank, 2),
        "unexplained_difference": text(&difference, 2),
        "differences": differences,
        "outstanding_checks": list(&req.outstanding_checks),
        "deposits_in_transit": list(&req.deposits_in_transit),
        "reconciliation_status": if difference.is_zero() { "balanced" } else { "review_needed" },
    })
}

pub fn reconcile_from_json(payload: &Value) -> Result<Value, String> {
    Ok(reconcile_bank(&read(payload)?))
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiquidityRatioRequest {
    #[serde(default)]
    pub company_id: String,
    pub current_assets: Money,
    pub current_liabilities: Money,
    #[serde(default)]
    pub inventory: Money,
    #[serde(default)]
    pub cash_and_equivalents: Money,
    #[serde(default)]
    pub marketable_securities: Money,
    /// What the company spends in a day. Without it nobody can say how many days the cash lasts.
    #[serde(default)]
    pub daily_expenses: Option<Money>,
}

/// How many times the bills that are due soon are covered.
///
/// A company with nothing due soon has no such ratio, and is answered null. The index is 30% of the current ratio, 40% of
/// the quick and 30% of the cash ratio; the word goes by the current ratio alone: strong above 2, adequate above 1.5.
///
/// Until 2026-12-26 every company was taken to spend 50,000 a day.
pub fn calculate_liquidity_ratios(req: &LiquidityRatioRequest) -> Value {
    let covered = |by: &Money| ratio(by, &req.current_liabilities);
    let ready = req.cash_and_equivalents.plus(&req.marketable_securities);
    let current = covered(&req.current_assets);
    let quick = covered(&req.current_assets.minus(&req.inventory));
    let cash = covered(&ready);
    let index = [(&current, 30), (&quick, 40), (&cash, 30)]
        .into_iter()
        .try_fold(Money::zero(), |sum, (part, weight)| {
            Some(sum.plus(&part.as_ref()?.times(&hundredths(weight))))
        });
    let days = req
        .daily_expenses
        .as_ref()
        .and_then(|spent| ratio(&ready, spent));
    let word = current.as_ref().map(|current| {
        if *current > Money::from_i64(2) {
            "strong"
        } else if *current > hundredths(150) {
            "adequate"
        } else {
            "weak"
        }
    });
    json!({
        "company_id": req.company_id,
        "current_ratio": text_or_null(current.as_ref(), 4),
        "quick_ratio": text_or_null(quick.as_ref(), 4),
        "cash_ratio": text_or_null(cash.as_ref(), 4),
        "defensive_interval": text_or_null(days.as_ref(), 2),
        "liquidity_index": text_or_null(index.as_ref(), 4),
        "assessment": word,
    })
}

pub fn ratios_from_json(payload: &Value) -> Result<Value, String> {
    Ok(calculate_liquidity_ratios(&read(payload)?))
}

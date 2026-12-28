//! The books of a foreign company in another currency, by IAS 21.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{above_zero, read, text};

#[derive(Debug, Clone, Deserialize)]
pub struct BalanceSheetItem {
    pub account: String,
    /// What the company owns, and income, are above zero; what it owes, and costs, are below.
    pub amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TranslationRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub subsidiary: String,
    pub functional_currency: String,
    pub presentation_currency: String,
    /// The rate at the end of the year.
    pub closing_rate: Money,
    /// The rate the income and the costs were earned at.
    pub avg_rate: Money,
    /// The rate the net assets were carried at until this year, and at which the company was bought.
    pub historical_rate: Money,
    #[serde(default)]
    pub net_assets: Vec<BalanceSheetItem>,
    #[serde(default)]
    pub income_statement: Vec<BalanceSheetItem>,
    #[serde(default)]
    pub goodwill: Money,
}

/// `/translate`, by IAS 21 paragraphs 39 to 41 and 47:
///
/// - everything the company owns and owes is translated at the closing rate, whether it is money or not, and so is the
///   goodwill;
/// - income and costs are translated at the average rate;
/// - `exchange_differences` is what is left over: the net assets at the closing rate, less the profit of the year at the
///   average rate and the rest at the historical rate;
/// - `cumulative_translation_adjustment` has the difference on the goodwill as well. It goes to other comprehensive income.
///
/// Until 2026-12-26 stock and buildings were translated at the historical rate, and the difference looked at money only,
/// between the closing and the average rate.
pub fn translate_financials(req: &TranslationRequest) -> Result<Value, String> {
    for (rate, name) in [
        (&req.closing_rate, "closing_rate"),
        (&req.avg_rate, "avg_rate"),
        (&req.historical_rate, "historical_rate"),
    ] {
        above_zero(rate, name)?;
    }
    let line = |item: &BalanceSheetItem, rate: &Money, name: &str| {
        json!({
            "account": item.account,
            "original": text(&item.amount, 2),
            "rate_used": rate,
            "rate_type": name,
            "translated": text(&item.amount.times(rate), 2),
        })
    };
    let assets = req
        .net_assets
        .iter()
        .map(|item| line(item, &req.closing_rate, "closing"));
    let income = req
        .income_statement
        .iter()
        .map(|item| line(item, &req.avg_rate, "average"));
    let details: Vec<Value> = assets.chain(income).collect();

    let net_assets = Money::sum(req.net_assets.iter().map(|item| &item.amount));
    let profit = Money::sum(req.income_statement.iter().map(|item| &item.amount));
    let before = net_assets.minus(&profit).times(&req.historical_rate);
    let translated = net_assets.times(&req.closing_rate);
    let earned = profit.times(&req.avg_rate);
    let difference = translated.minus(&earned).minus(&before);
    let goodwill = req.goodwill.times(&req.closing_rate);
    let on_goodwill = goodwill.minus(&req.goodwill.times(&req.historical_rate));
    Ok(json!({
        "company_id": req.company_id,
        "subsidiary": req.subsidiary,
        "functional_currency": req.functional_currency,
        "presentation_currency": req.presentation_currency,
        "translated_net_assets": text(&translated, 2),
        "translated_income": text(&earned, 2),
        "goodwill_translated": text(&goodwill, 2),
        "exchange_differences": text(&difference, 2),
        "cumulative_translation_adjustment": text(&difference.plus(&on_goodwill), 2),
        "details": details,
    }))
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    translate_financials(&read(payload)?)
}

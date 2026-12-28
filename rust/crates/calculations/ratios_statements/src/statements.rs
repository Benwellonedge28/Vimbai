//! The balance sheet and the income statement with their totals, seven ratios and a score.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{as_sent, hundredths, read, Lines};
use vimbai_common::Money;

use crate::{minus, over, plus, share, shown};

#[derive(Debug, Clone, Deserialize)]
struct Request {
    company_id: String,
    period: String,
    #[serde(default)]
    balance_sheet: Map<String, Value>,
    #[serde(default)]
    income_statement: Map<String, Value>,
    #[serde(default)]
    cash_flow: Map<String, Value>,
    #[serde(default)]
    equity_statement: Map<String, Value>,
}

/// The statements. The cash flow and the statement of the equity are answered as they were sent.
///
/// - the equity is what is left of the assets after the debts, and the profit before interest is `ebitda` less the wear;
/// - a line that was not sent is in `missing_figures`, and what needs it is null. A company with no such debts sends 0;
/// - the score is a quarter each for a current ratio of 2, a margin of 20%, few debts and a return of 30% on the equity, and is
///   never more than 100.
///
/// Until 2026-12-26 a line that was not sent was zero, and a company without current debts was said to have little to pay with.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let mut sheet = Lines::of(&request.balance_sheet);
    let current = sheet.need("current_assets")?;
    let assets = plus(current.as_ref(), sheet.need("non_current_assets")?.as_ref());
    let soon = sheet.need("current_liabilities")?;
    let debts = plus(
        soon.as_ref(),
        sheet.need("non_current_liabilities")?.as_ref(),
    );
    let stock = sheet.need("inventory")?;
    let mut income = Lines::of(&request.income_statement);
    let revenue = income.need("revenue")?;
    let profit = income.need("net_income")?;
    let ebit = minus(
        income.need("ebitda")?.as_ref(),
        income.need("depreciation")?.as_ref(),
    );
    let cogs = income.need("cogs")?;
    let mut missing = sheet.missing;
    missing.extend(income.missing);

    let equity = minus(assets.as_ref(), debts.as_ref());
    let liquid = over(current.as_ref(), soon.as_ref());
    let quick = over(
        minus(current.as_ref(), stock.as_ref()).as_ref(),
        soon.as_ref(),
    );
    let geared = over(debts.as_ref(), equity.as_ref());
    let on_equity = share(profit.as_ref(), equity.as_ref());
    let margin = share(profit.as_ref(), revenue.as_ref());
    let gross = share(
        minus(revenue.as_ref(), cogs.as_ref()).as_ref(),
        revenue.as_ref(),
    );

    let quarter =
        |part: &Money, of: i64| part.times(&Money::from_i64(25)).over(&Money::from_i64(of));
    let score = match (&liquid, &margin, &geared, &on_equity) {
        (Some(liquid), Some(margin), Some(geared), Some(on_equity)) => Some(
            quarter(liquid, 2)
                .plus(&quarter(margin, 20))
                .plus(&quarter(&Money::from_i64(100).minus(geared), 100))
                .plus(&quarter(on_equity, 30))
                .min(Money::from_i64(100)),
        ),
        _ => None,
    };

    let mut recommendations = Vec::new();
    if equity.as_ref().is_some_and(Money::is_negative) {
        recommendations.push("Liabilities exceed assets - review the capital of the company");
    }
    if liquid
        .as_ref()
        .is_some_and(|times| *times < hundredths(150))
    {
        recommendations.push("Low liquidity - improve working capital");
    }
    if on_equity
        .as_ref()
        .is_some_and(|part| *part < Money::from_i64(10))
    {
        recommendations.push("Low return on equity - improve profitability");
    }
    if geared
        .as_ref()
        .is_some_and(|times| *times > Money::from_i64(2))
    {
        recommendations.push("High leverage - reduce debt levels");
    }

    let sum = |amount: &Option<Money>| amount.as_ref().map(as_sent);
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "statements": {
            "balance_sheet": {
                "total_assets": sum(&assets),
                "total_liabilities": sum(&debts),
                "equity": sum(&equity),
            },
            "income_statement": {
                "revenue": sum(&revenue),
                "net_income": sum(&profit),
                "ebit": sum(&ebit),
            },
            "cash_flow": request.cash_flow,
            "equity_statement": request.equity_statement,
        },
        "key_ratios": {
            "current_ratio": shown(liquid, 2),
            "quick_ratio": shown(quick, 2),
            "debt_to_equity": shown(geared, 2),
            "roe": shown(on_equity, 2),
            "roa": shown(share(profit.as_ref(), assets.as_ref()), 2),
            "profit_margin": shown(margin, 2),
            "gross_margin": shown(gross, 2),
        },
        "financial_health_score": shown(score, 2),
        "missing_figures": missing,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> Value {
        json!({
            "company_id": "c1", "period": "2026",
            "balance_sheet": { "current_assets": 400_000, "non_current_assets": 600_000, "current_liabilities": 200_000,
                               "non_current_liabilities": 300_000, "inventory": 100_000 },
            "income_statement": { "revenue": 1_000_000, "net_income": 150_000, "ebitda": 260_000,
                                  "depreciation": 60_000, "cogs": 600_000 },
            "cash_flow": { "operating": "120000" }
        })
    }

    #[test]
    fn the_statements_of_a_healthy_company() {
        let out = prepare_from_json(&company()).unwrap();
        assert_eq!(
            out["statements"],
            json!({
                "balance_sheet": { "total_assets": "1000000.00", "total_liabilities": "500000.00", "equity": "500000.00" },
                "income_statement": { "revenue": "1000000.00", "net_income": "150000.00", "ebit": "200000.00" },
                "cash_flow": { "operating": "120000" }, "equity_statement": {}
            })
        );
        assert_eq!(
            out["key_ratios"],
            json!({ "current_ratio": "2.00", "quick_ratio": "1.50", "debt_to_equity": "1.00", "roe": "30.00",
                    "roa": "15.00", "profit_margin": "15.00", "gross_margin": "40.00" })
        );
        // 25, 18.75, 24.75 and 25
        assert_eq!(out["financial_health_score"], "93.50");
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn a_weak_company_is_told_why() {
        let mut asked = company();
        asked["balance_sheet"] = json!({ "current_assets": 100_000, "non_current_assets": 400_000,
            "current_liabilities": 100_000, "non_current_liabilities": 350_000, "inventory": 50_000 });
        asked["income_statement"]["net_income"] = json!(2_000);
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(out["key_ratios"]["debt_to_equity"], "9.00");
        assert_eq!(out["key_ratios"]["roe"], "4.00");
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 3);
        asked["balance_sheet"]["current_liabilities"] = json!(900_000);
        let out = prepare_from_json(&asked).unwrap();
        assert!(out["key_ratios"]["roe"].is_null());
        assert!(out["financial_health_score"].is_null());
        assert!(out["recommendations"][0]
            .as_str()
            .unwrap()
            .starts_with("Liabilities exceed"));
    }

    #[test]
    fn long_figures_still_balance() {
        let mut asked = company();
        asked["balance_sheet"] = json!({ "current_assets": "123456789012345678901.55", "non_current_assets": "0.45",
            "current_liabilities": "123456789012345678902", "non_current_liabilities": 0 });
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(
            out["statements"]["balance_sheet"],
            json!({ "total_assets": "123456789012345678902.00", "total_liabilities": "123456789012345678902.00",
                    "equity": "0.00" })
        );
        assert_eq!(out["missing_figures"], json!(["inventory"]));
    }

    #[test]
    fn a_line_that_was_not_sent_is_named_and_not_zero() {
        let out = prepare_from_json(&json!({ "company_id": "c1", "period": "2026" })).unwrap();
        assert!(out["statements"]["balance_sheet"]["total_assets"].is_null());
        assert!(out["key_ratios"]["roe"].is_null());
        assert_eq!(out["missing_figures"].as_array().unwrap().len(), 10);
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn a_company_without_current_debts_is_not_short_of_money() {
        let mut asked = company();
        asked["balance_sheet"]["current_liabilities"] = json!(0);
        let out = prepare_from_json(&asked).unwrap();
        assert!(out["key_ratios"]["current_ratio"].is_null());
        assert_eq!(out["recommendations"], json!([]));
    }
}

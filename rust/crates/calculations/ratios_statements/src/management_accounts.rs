//! A month in short: what came in, what it cost, what the company has and owes.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{as_sent, read, Lines};
use vimbai_common::Money;

use crate::{minus, over, plus, share, shown};

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    #[serde(default)]
    revenue_items: Option<Map<String, Value>>,
    #[serde(default)]
    cost_items: Option<Map<String, Value>>,
    #[serde(default)]
    balance_sheet_items: Map<String, Value>,
}

/// All of the items together. When they were not sent, or one of them has no amount, there is no such sum.
fn total(
    items: Option<&Map<String, Value>>,
    name: &str,
    missing: &mut Vec<String>,
) -> Result<Option<Money>, String> {
    let Some(items) = items else {
        missing.push(name.to_string());
        return Ok(None);
    };
    let mut lines = Lines::of(items);
    let mut amounts = Vec::with_capacity(items.len());
    for item in items.keys() {
        amounts.push(lines.need(item)?);
    }
    missing.extend(lines.missing);
    let all: Option<Vec<Money>> = amounts.into_iter().collect();
    Ok(all.map(|all| Money::sum(all.iter())))
}

/// The accounts.
///
/// - every item of revenue and of cost counts, whatever its name. The costs are those before interest, tax and wear;
/// - what was not sent is in `missing_figures`, and what needs it is null;
/// - a company with no current debts sends 0. Its working capital is then all its current assets, and it has no current ratio.
///
/// Until 2026-12-26 a company that did not send its current debts had one dollar of them.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let mut missing = Vec::new();
    let revenue = total(
        request.revenue_items.as_ref(),
        "revenue_items",
        &mut missing,
    )?;
    let costs = total(request.cost_items.as_ref(), "cost_items", &mut missing)?;
    let none = Map::new();
    let mut cost_lines = Lines::of(request.cost_items.as_ref().unwrap_or(&none));
    let cogs = cost_lines.need("cogs")?;
    let opex = cost_lines.need("opex")?;
    let mut sheet = Lines::of(&request.balance_sheet_items);
    let current = sheet.need("current_assets")?;
    let fixed = sheet.need("non_current_assets")?;
    let soon = sheet.need("current_liabilities")?;
    let later = sheet.need("non_current_liabilities")?;
    for name in cost_lines.missing.into_iter().chain(sheet.missing) {
        if !missing.contains(&name) {
            missing.push(name);
        }
    }

    let gross = minus(revenue.as_ref(), cogs.as_ref());
    let ebitda = minus(revenue.as_ref(), costs.as_ref());
    let assets = plus(current.as_ref(), fixed.as_ref());
    let debts = plus(soon.as_ref(), later.as_ref());
    let sum = |amount: &Option<Money>| amount.as_ref().map(as_sent);
    let gross_margin = shown(share(gross.as_ref(), revenue.as_ref()), 2);
    let liquid = shown(over(current.as_ref(), soon.as_ref()), 2);
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "pnl_statement": {
            "revenue": sum(&revenue),
            "cogs": sum(&cogs),
            "gross_profit": sum(&gross),
            "opex": sum(&opex),
            "ebitda": sum(&ebitda),
            "gross_margin": gross_margin,
        },
        "balance_sheet": {
            "total_assets": sum(&assets),
            "total_liabilities": sum(&debts),
            "net_assets": sum(&minus(assets.as_ref(), debts.as_ref())),
        },
        "working_capital": {
            "working_capital": sum(&minus(current.as_ref(), soon.as_ref())),
            "current_ratio": liquid,
        },
        "key_ratios": {
            "gross_margin_pct": gross_margin,
            "ebitda_margin_pct": shown(share(ebitda.as_ref(), revenue.as_ref()), 2),
            "current_ratio": liquid,
        },
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month() -> Value {
        json!({
            "company_id": "c1", "period": "2026-Q1",
            "revenue_items": { "sales": 500_000, "service": 50_000 },
            "cost_items": { "cogs": 300_000, "opex": 100_000, "admin": 20_000 },
            "balance_sheet_items": { "current_assets": 200_000, "non_current_assets": 500_000,
                                     "current_liabilities": 100_000, "non_current_liabilities": 200_000 }
        })
    }

    #[test]
    fn the_accounts_of_a_quarter() {
        let out = prepare_from_json(&month()).unwrap();
        assert_eq!(
            out["pnl_statement"],
            json!({ "revenue": "550000.00", "cogs": "300000.00", "gross_profit": "250000.00", "opex": "100000.00",
                    "ebitda": "130000.00", "gross_margin": "45.45" })
        );
        assert_eq!(
            out["balance_sheet"],
            json!({ "total_assets": "700000.00", "total_liabilities": "300000.00", "net_assets": "400000.00" })
        );
        assert_eq!(
            out["working_capital"],
            json!({ "working_capital": "100000.00", "current_ratio": "2.00" })
        );
        assert_eq!(out["key_ratios"]["ebitda_margin_pct"], "23.64");
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn no_debts_and_debts_not_sent_are_two_things() {
        let mut asked = month();
        asked["balance_sheet_items"] = json!({ "current_assets": 200, "current_liabilities": 0 });
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(
            out["working_capital"],
            json!({ "working_capital": "200.00", "current_ratio": null })
        );
        asked["balance_sheet_items"] = json!({ "current_assets": 200 });
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(
            out["working_capital"],
            json!({ "working_capital": null, "current_ratio": null })
        );
        assert_eq!(
            out["missing_figures"],
            json!([
                "non_current_assets",
                "current_liabilities",
                "non_current_liabilities"
            ])
        );
    }

    #[test]
    fn without_revenue_there_is_a_loss_and_no_margin() {
        let mut asked = month();
        asked["revenue_items"] = json!({});
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(out["pnl_statement"]["ebitda"], "-420000.00");
        assert!(out["pnl_statement"]["gross_margin"].is_null());
    }

    #[test]
    fn a_long_item_keeps_its_cent_and_an_unreadable_one_is_refused() {
        let mut asked = month();
        asked["revenue_items"] = json!({ "sales": "123456789012345678901.25", "service": "0.005" });
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(out["pnl_statement"]["revenue"], "123456789012345678901.255");
        asked["revenue_items"]["service"] = Value::Null;
        let out = prepare_from_json(&asked).unwrap();
        assert!(out["pnl_statement"]["revenue"].is_null());
        assert_eq!(out["missing_figures"], json!(["service"]));
        asked["revenue_items"]["service"] = json!("some");
        assert!(prepare_from_json(&asked).unwrap_err().contains("service"));
    }
}

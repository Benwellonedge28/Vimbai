//! The three statements with their totals, and the four figures a reader asks for first.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::money::amount_of;
use vimbai_common::Money;

use crate::{percent, ratio, read, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    report_date: Option<String>,
    #[serde(default)]
    period: String,
    #[serde(default)]
    balance_sheet: Map<String, Value>,
    #[serde(default)]
    income_statement: Map<String, Value>,
    #[serde(default)]
    cash_flow: Map<String, Value>,
}

/// The lines of a statement by name, and the names of those that were asked for and are not there.
pub(crate) struct Lines<'a> {
    pub lines: &'a Map<String, Value>,
    pub missing: Vec<String>,
}

impl<'a> Lines<'a> {
    pub fn of(lines: &'a Map<String, Value>) -> Self {
        Self {
            lines,
            missing: Vec::new(),
        }
    }

    /// One line; nothing when it was not sent. One that cannot be read is refused.
    pub fn read(&self, name: &str) -> Result<Option<Money>, String> {
        match self.lines.get(name) {
            None | Some(Value::Null) => Ok(None),
            sent => amount_of(sent)
                .map(Some)
                .map_err(|why| format!("{name}: {why}")),
        }
    }

    /// The same, and it is noted when it is not there.
    pub fn need(&mut self, name: &str) -> Result<Option<Money>, String> {
        let line = self.read(name)?;
        if line.is_none() {
            self.missing.push(name.to_string());
        }
        Ok(line)
    }
}

/// The report. The lines that were sent are answered as they were sent, with the totals beside them.
///
/// - the equity is what is left of the assets after the debts;
/// - a line that was not sent is in `missing_figures`, what needs it is null, and the report is `Incomplete`. A company without
///   such debts sends 0;
/// - without any equity there is no return on it.
///
/// Until 2026-12-26 a missing line was zero, one sent as text was zero too, and a company without current debts had one
/// dollar of them.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let mut sheet = Lines::of(&request.balance_sheet);
    let current = sheet.need("current_assets")?;
    let assets = current
        .as_ref()
        .zip(sheet.need("non_current_assets")?)
        .map(|(a, b)| a.plus(&b));
    let soon = sheet.need("current_liabilities")?;
    let debts = soon
        .as_ref()
        .zip(sheet.need("non_current_liabilities")?)
        .map(|(a, b)| a.plus(&b));
    let equity = assets
        .as_ref()
        .zip(debts.as_ref())
        .map(|(assets, debts)| assets.minus(debts));
    let mut income = Lines::of(&request.income_statement);
    let revenue = income.need("revenue")?;
    let cogs = income.need("cogs")?;
    let profit = income.need("net_income")?;
    let mut missing = sheet.missing;
    missing.extend(income.missing);

    let part = |part: Option<&Money>, whole: Option<&Money>| {
        part.zip(whole)
            .and_then(|(part, whole)| percent(part, whole))
    };
    let own = equity.as_ref().filter(|equity| **equity > Money::zero());
    let gross = revenue
        .as_ref()
        .zip(cogs.as_ref())
        .map(|(revenue, cogs)| revenue.minus(cogs));
    let on_equity = part(profit.as_ref(), own);
    let liquid = current
        .as_ref()
        .zip(soon.as_ref())
        .and_then(|(have, owe)| ratio(have, owe));
    let geared = debts
        .as_ref()
        .zip(own)
        .and_then(|(debts, own)| ratio(debts, own));

    let mut sheet = request.balance_sheet.clone();
    for (name, total) in [
        ("total_assets", &assets),
        ("total_liabilities", &debts),
        ("total_equity", &equity),
    ] {
        sheet.insert(name.to_string(), text_or_null(total.as_ref(), 2));
    }
    let mut statement = request.income_statement.clone();
    for (name, amount) in [("gross_margin", &gross), ("net_margin", &profit)] {
        let margin = part(amount.as_ref(), revenue.as_ref());
        statement.insert(name.to_string(), text_or_null(margin.as_ref(), 2));
    }

    let mut recommendations = Vec::new();
    if equity.as_ref().is_some_and(Money::is_negative) {
        recommendations.push("Liabilities exceed assets - review the capital of the company");
    }
    if on_equity
        .as_ref()
        .is_some_and(|part| *part < Money::from_i64(10))
    {
        recommendations.push("Low ROE - improve profitability or efficiency");
    }
    let enough = Money::from_i64(3).over(&Money::from_i64(2));
    if liquid.as_ref().is_some_and(|times| *times < enough) {
        recommendations.push("Low liquidity - improve working capital");
    }
    Ok(json!({
        "company_id": request.company_id,
        "report_date": request.report_date,
        "period": request.period,
        "financial_statements": {
            "balance_sheet": sheet,
            "income_statement": statement,
            "cash_flow": request.cash_flow,
        },
        "key_metrics": {
            "roe": text_or_null(on_equity.as_ref(), 2),
            "roa": text_or_null(part(profit.as_ref(), assets.as_ref()).as_ref(), 2),
            "current_ratio": text_or_null(liquid.as_ref(), 2),
            "debt_to_equity": text_or_null(geared.as_ref(), 2),
        },
        "report_status": if missing.is_empty() { "Ready" } else { "Incomplete" },
        "missing_figures": missing,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({
            "company_id": "c1", "period": "2026", "report_date": "2026-11-02",
            "balance_sheet": { "current_assets": 400000, "non_current_assets": "1600000",
                               "current_liabilities": 250000, "non_current_liabilities": 500000 },
            "income_statement": { "revenue": 2000000, "cogs": 1100000, "net_income": 150000 },
            "cash_flow": { "operating": 300000, "investing": -100000 },
        })
    }

    #[test]
    fn the_totals_and_the_figures_follow_from_the_lines() {
        let out = report_from_json(&asked()).unwrap();
        let sheet = &out["financial_statements"]["balance_sheet"];
        assert_eq!(sheet["total_assets"], "2000000.00");
        assert_eq!(sheet["total_liabilities"], "750000.00");
        assert_eq!(sheet["total_equity"], "1250000.00");
        let income = &out["financial_statements"]["income_statement"];
        assert_eq!(
            (&income["gross_margin"], &income["net_margin"]),
            (&json!("45.00"), &json!("7.50"))
        );
        assert_eq!(income["revenue"], 2000000);
        let figures = json!({ "roe": "12.00", "roa": "7.50", "current_ratio": "1.60", "debt_to_equity": "0.60" });
        assert_eq!(out["key_metrics"], figures);
        assert_eq!(out["report_status"], "Ready");
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn a_line_that_was_not_sent_is_named() {
        let mut asked = asked();
        asked["balance_sheet"]["current_liabilities"] = Value::Null;
        let out = report_from_json(&asked).unwrap();
        assert_eq!(out["report_status"], "Incomplete");
        assert_eq!(out["missing_figures"], json!(["current_liabilities"]));
        assert!(out["key_metrics"]["current_ratio"].is_null());
        assert!(out["key_metrics"]["roe"].is_null());
        assert_eq!(out["key_metrics"]["roa"], "7.50");
        asked["balance_sheet"]["current_assets"] = json!("lots");
        assert!(report_from_json(&asked)
            .unwrap_err()
            .contains("current_assets"));
    }

    #[test]
    fn a_company_that_owes_more_than_it_has_has_no_return_on_equity() {
        let mut asked = asked();
        asked["balance_sheet"]["current_liabilities"] = json!(2000000);
        let out = report_from_json(&asked).unwrap();
        assert!(
            out["key_metrics"]["roe"].is_null() && out["key_metrics"]["debt_to_equity"].is_null()
        );
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 2);
    }
}

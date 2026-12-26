//! IAS 34: a report before the year is over, from the figures of the books.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    from_zero_to, not_below_zero, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

fn yes() -> bool {
    true
}

fn ifrs() -> String {
    "IFRS".to_string()
}

/// Costs are sent as amounts above zero.
#[derive(Debug, Clone, Default, Deserialize)]
struct Income {
    revenue: Option<Money>,
    cost_of_sales: Option<Money>,
    #[serde(default)]
    other_income: Money,
    distribution_costs: Option<Money>,
    administrative_expenses: Option<Money>,
    finance_costs: Option<Money>,
    /// Without it, `estimated_annual_tax_rate` gives it.
    income_tax_expense: Option<Money>,
}

/// The same with its totals. A total that needs a line that was not sent is null.
struct Statement {
    revenue: Option<Money>,
    gross: Option<Money>,
    operating: Option<Money>,
    before_tax: Option<Money>,
    tax: Option<Money>,
    after_tax: Option<Money>,
    answer: Value,
}

fn less(from: &Option<Money>, part: &Option<Money>) -> Option<Money> {
    Some(from.as_ref()?.minus(part.as_ref()?))
}

fn statement(
    lines: &Income,
    name: &str,
    tax_rate: Option<&Money>,
    missing: &mut Vec<String>,
) -> Statement {
    for (line, sent) in [
        ("revenue", &lines.revenue),
        ("cost_of_sales", &lines.cost_of_sales),
        ("distribution_costs", &lines.distribution_costs),
        ("administrative_expenses", &lines.administrative_expenses),
        ("finance_costs", &lines.finance_costs),
    ] {
        if sent.is_none() {
            missing.push(format!("{name}.{line}"));
        }
    }
    let gross = less(&lines.revenue, &lines.cost_of_sales);
    let operating = gross.as_ref().map(|gross| gross.plus(&lines.other_income));
    let operating = less(&operating, &lines.distribution_costs);
    let operating = less(&operating, &lines.administrative_expenses);
    let before_tax = less(&operating, &lines.finance_costs);
    let tax = lines.income_tax_expense.clone().or_else(|| {
        let tax = before_tax.as_ref()?.times(tax_rate?);
        Some(tax.round(2))
    });
    if tax.is_none() {
        missing.push(format!("{name}.income_tax_expense"));
    }
    let after_tax = less(&before_tax, &tax);
    let written = |amount: &Option<Money>| text_or_null(amount.as_ref(), 2);
    let answer = json!({
        "revenue": written(&lines.revenue),
        "cost_of_sales": written(&lines.cost_of_sales),
        "gross_profit": written(&gross),
        "other_income": text(&lines.other_income, 2),
        "distribution_costs": written(&lines.distribution_costs),
        "administrative_expenses": written(&lines.administrative_expenses),
        "operating_profit": written(&operating),
        "finance_costs": written(&lines.finance_costs),
        "profit_before_tax": written(&before_tax),
        "income_tax_expense": written(&tax),
        "profit_after_tax": written(&after_tax),
    });
    Statement {
        revenue: lines.revenue.clone(),
        gross,
        operating,
        before_tax,
        tax,
        after_tax,
        answer,
    }
}

type Lines = BTreeMap<String, Money>;

#[derive(Debug, Clone, Deserialize)]
struct BalanceSheet {
    assets: Lines,
    liabilities: Lines,
    equity: Lines,
}

impl BalanceSheet {
    fn equity(&self) -> Money {
        Money::sum(self.equity.values())
    }

    fn answer(&self) -> Value {
        let written = |lines: &Lines| -> BTreeMap<String, Value> {
            let each = lines.iter();
            each.map(|(name, amount)| (name.clone(), text(amount, 2)))
                .collect()
        };
        let assets = Money::sum(self.assets.values());
        let liabilities = Money::sum(self.liabilities.values());
        let difference = assets.minus(&liabilities).minus(&self.equity());
        json!({
            "assets": written(&self.assets),
            "liabilities": written(&self.liabilities),
            "equity": written(&self.equity),
            "total_assets": text(&assets, 2),
            "total_liabilities": text(&liabilities, 2),
            "total_equity": text(&self.equity(), 2),
            "difference": text(&difference, 2),
            "balances": difference.is_zero(),
        })
    }
}

/// Money given to the owners is sent as an amount above zero.
#[derive(Debug, Clone, Deserialize)]
struct Equity {
    opening_balance: Money,
    #[serde(default)]
    other_comprehensive_income: Money,
    #[serde(default)]
    dividends_paid: Money,
    #[serde(default)]
    share_issue: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct CashFlow {
    operating_activities: Money,
    investing_activities: Money,
    financing_activities: Money,
    opening_cash: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Shares {
    weighted_average: Money,
    #[serde(default)]
    diluted: Option<Money>,
}

/// The whole report. Every figure is the caller's own, and what is missing is named.
///
/// Until 2026-12-26 every company had the same report: sales of 2,500,000 for each quarter, and everything else a fixed
/// part of them.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        company_id: String,
        #[serde(default)]
        period: Value,
        #[serde(default)]
        currency: Option<String>,
        #[serde(default = "ifrs")]
        accounting_standard: String,
        #[serde(default = "yes")]
        include_comparatives: bool,
        #[serde(default)]
        include_segment_breakdown: bool,
        #[serde(default)]
        segments: Option<Value>,
        income: Income,
        /// The same months a year ago.
        #[serde(default)]
        comparative_income: Option<Income>,
        /// From the start of the year. In the first period it is the period itself.
        #[serde(default)]
        year_to_date: Option<Income>,
        #[serde(default)]
        balance_sheet: Option<BalanceSheet>,
        #[serde(default)]
        comparative_balance_sheet: Option<BalanceSheet>,
        #[serde(default)]
        equity: Option<Equity>,
        #[serde(default)]
        cash_flow: Option<CashFlow>,
        #[serde(default)]
        shares: Option<Shares>,
        /// What the tax of the whole year is expected to be, as a part of its profit, from 0 to 1.
        #[serde(default)]
        estimated_annual_tax_rate: Option<Money>,
    }
    let request: Request = read(payload)?;
    let rate = request.estimated_annual_tax_rate.as_ref();
    if let Some(rate) = rate {
        from_zero_to(rate, 1, "estimated_annual_tax_rate")?;
    }
    let mut missing = Vec::new();
    let now = statement(&request.income, "income", rate, &mut missing);
    let before = if request.include_comparatives {
        let lines = request.comparative_income.as_ref();
        if lines.is_none() {
            missing.push("comparative_income".to_string());
        }
        // last year has its own tax
        lines.map(|lines| statement(lines, "comparative_income", None, &mut missing))
    } else {
        None
    };
    let to_date = match &request.year_to_date {
        Some(lines) => Some(statement(lines, "year_to_date", rate, &mut missing)),
        None if request.period["period_number"] == 1 => None,
        None => {
            missing.push("year_to_date".to_string());
            None
        }
    };
    let to_date = match (&to_date, &request.period["period_number"]) {
        (Some(to_date), _) => to_date.answer.clone(),
        (None, first) if *first == 1 => now.answer.clone(),
        (None, _) => Value::Null,
    };

    let sheet = request.balance_sheet.as_ref();
    for (name, absent) in [
        ("balance_sheet", sheet.is_none()),
        ("equity", request.equity.is_none()),
        ("cash_flow", request.cash_flow.is_none()),
        ("shares", request.shares.is_none()),
        (
            "segments",
            request.include_segment_breakdown && request.segments.is_none(),
        ),
    ] {
        if absent {
            missing.push(name.to_string());
        }
    }
    let equity = request.equity.as_ref().map(|equity| {
        let closing = now.after_tax.as_ref().map(|profit| {
            equity
                .opening_balance
                .plus(profit)
                .plus(&equity.other_comprehensive_income)
                .plus(&equity.share_issue)
                .minus(&equity.dividends_paid)
        });
        let agrees = closing.as_ref().zip(sheet);
        json!({
            "opening_balance": text(&equity.opening_balance, 2),
            "profit_for_period": text_or_null(now.after_tax.as_ref(), 2),
            "other_comprehensive_income": text(&equity.other_comprehensive_income, 2),
            "dividends_paid": text(&equity.dividends_paid, 2),
            "share_issue": text(&equity.share_issue, 2),
            "closing_balance": text_or_null(closing.as_ref(), 2),
            "agrees_with_balance_sheet": agrees.map(|(closing, sheet)| *closing == sheet.equity()),
        })
    });
    let cash = request.cash_flow.as_ref().map(|cash| {
        let net = cash
            .operating_activities
            .plus(&cash.investing_activities)
            .plus(&cash.financing_activities);
        json!({
            "operating_activities": text(&cash.operating_activities, 2),
            "investing_activities": text(&cash.investing_activities, 2),
            "financing_activities": text(&cash.financing_activities, 2),
            "net_cash_flow": text(&net, 2),
            "opening_cash": text(&cash.opening_cash, 2),
            "closing_cash": text(&cash.opening_cash.plus(&net), 2),
        })
    });
    let each_share = match &request.shares {
        None => Value::Null,
        Some(shares) => {
            not_below_zero(&shares.weighted_average, "shares.weighted_average")?;
            let diluted = shares.diluted.as_ref().unwrap_or(&shares.weighted_average);
            not_below_zero(diluted, "shares.diluted")?;
            let earned = |shares: &Money| ratio(now.after_tax.as_ref()?, shares);
            json!({
                "basic_eps": text_or_null(earned(&shares.weighted_average).as_ref(), 4),
                "diluted_eps": text_or_null(earned(diluted).as_ref(), 4),
                "weighted_average_shares": shares.weighted_average,
                "diluted_shares": diluted,
            })
        }
    };
    let of_revenue = |part: &Option<Money>| percent(part.as_ref()?, now.revenue.as_ref()?);
    let growth = before.as_ref().and_then(|before| {
        let was = before.revenue.as_ref()?;
        percent(&now.revenue.as_ref()?.minus(was), was)
    });
    let tax_rate = now.tax.as_ref().zip(now.before_tax.as_ref());
    let tax_rate = tax_rate.and_then(|(tax, profit)| ratio(tax, profit));
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "currency": request.currency,
        "accounting_standard": request.accounting_standard,
        "revenue": now.answer,
        "comparative_revenue": before.map(|before| before.answer),
        "balance_sheet": sheet.map(BalanceSheet::answer),
        "comparative_balance_sheet":
            request.comparative_balance_sheet.as_ref().map(BalanceSheet::answer),
        "changes_in_equity": equity,
        "cash_flow": cash,
        "earnings_per_share": each_share,
        "year_to_date": to_date,
        "effective_tax_rate": text_or_null(tax_rate.as_ref(), 4),
        "segments": request.segments,
        "management_commentary": {
            "revenue_change": text_or_null(growth.as_ref(), 1),
            "gross_margin": text_or_null(of_revenue(&now.gross).as_ref(), 1),
            "operating_margin": text_or_null(of_revenue(&now.operating).as_ref(), 1),
        },
        "missing_figures": missing,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Period {
    revenue: Money,
    profit: Money,
    cash_flow: Money,
}

/// What the periods so far add up to. One period can be sent without a list.
pub fn year_to_date_from_json(payload: &Value) -> Result<Value, String> {
    let year = payload.get("year").ok_or("year is required")?;
    let periods: Vec<Period> = match payload.get("periods") {
        Some(periods) => read(periods)?,
        None => vec![read(payload)?],
    };
    if periods.is_empty() {
        return Err("periods must contain at least one reported period".to_string());
    }
    let of = |figure: fn(&Period) -> &Money| text(&Money::sum(periods.iter().map(figure)), 2);
    Ok(json!({
        "year": year,
        "periods_included": periods.len(),
        "ytd_revenue": of(|period| &period.revenue),
        "ytd_profit": of(|period| &period.profit),
        "ytd_cash_flow": of(|period| &period.cash_flow),
    }))
}

/// The tax as a part of the profit, beside the rate of the law when it was sent.
pub fn effective_tax_rate_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        profit_before_tax: Money,
        income_tax_expense: Money,
        #[serde(default)]
        standard_tax_rate: Option<Money>,
    }
    let request: Request = read(payload)?;
    let rate = ratio(&request.income_tax_expense, &request.profit_before_tax);
    let standard = request.standard_tax_rate.as_ref();
    let apart = rate.as_ref().zip(standard);
    let apart = apart.map(|(rate, standard)| rate.minus(standard));
    Ok(json!({
        "profit_before_tax": text(&request.profit_before_tax, 2),
        "income_tax_expense": text(&request.income_tax_expense, 2),
        "effective_tax_rate": text_or_null(rate.as_ref(), 4),
        "standard_tax_rate": standard,
        "difference": text_or_null(apart.as_ref(), 4),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({
            "company_id": "c-1", "currency": "USD", "period": {"period_number": 1, "year": 2026},
            "income": {"revenue": "1000", "cost_of_sales": "550", "other_income": "30",
                "distribution_costs": "80", "administrative_expenses": "120", "finance_costs": "20"},
            "comparative_income": {"revenue": "800", "cost_of_sales": "500", "distribution_costs": "1",
                "administrative_expenses": "1", "finance_costs": "1", "income_tax_expense": "9"},
            "estimated_annual_tax_rate": "0.25",
            "balance_sheet": {"assets": {"cash": "300", "stock": "900"},
                "liabilities": {"loans": "500"}, "equity": {"shares": "505", "earnings": "195"}},
            "equity": {"opening_balance": "515", "dividends_paid": "10"},
            "cash_flow": {"operating_activities": "150", "investing_activities": "-60",
                "financing_activities": "10", "opening_cash": "200"},
            "shares": {"weighted_average": "100", "diluted": "120"}})
    }

    #[test]
    fn a_report_is_made_of_the_figures_of_the_books() {
        let out = report_from_json(&asked()).unwrap();
        assert_eq!(out["revenue"]["operating_profit"], "280.00");
        assert_eq!(out["revenue"]["income_tax_expense"], "65.00");
        assert_eq!(out["revenue"]["profit_after_tax"], "195.00");
        assert_eq!(out["year_to_date"], out["revenue"]);
        assert_eq!(out["effective_tax_rate"], "0.2500");
        assert_eq!(out["management_commentary"]["revenue_change"], "25.0");
        assert_eq!(out["management_commentary"]["gross_margin"], "45.0");
        assert_eq!(out["earnings_per_share"]["basic_eps"], "1.9500");
        assert_eq!(out["earnings_per_share"]["diluted_eps"], "1.6250");
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn the_statements_are_checked_against_each_other() {
        let out = report_from_json(&asked()).unwrap();
        assert_eq!(out["balance_sheet"]["balances"], true);
        assert_eq!(out["changes_in_equity"]["closing_balance"], "700.00");
        assert_eq!(out["changes_in_equity"]["agrees_with_balance_sheet"], true);
        assert_eq!(out["cash_flow"]["net_cash_flow"], "100.00");
        assert_eq!(out["cash_flow"]["closing_cash"], "300.00");
        let mut wrong = asked();
        wrong["balance_sheet"]["assets"]["stock"] = json!("901");
        let out = report_from_json(&wrong).unwrap();
        assert_eq!(out["balance_sheet"]["difference"], "1.00");
        assert_eq!(out["balance_sheet"]["balances"], false);
    }

    #[test]
    fn what_was_not_sent_is_named_and_not_made_up() {
        let out = report_from_json(&json!({"company_id": "c-1", "period": {"period_number": 2},
            "income": {"revenue": "1000"}}))
        .unwrap();
        assert_eq!(out["revenue"]["gross_profit"], Value::Null);
        assert_eq!(out["revenue"]["profit_after_tax"], Value::Null);
        assert_eq!(out["cash_flow"], Value::Null);
        assert_eq!(out["year_to_date"], Value::Null);
        let missing = out["missing_figures"].as_array().unwrap();
        for name in [
            "income.cost_of_sales",
            "comparative_income",
            "year_to_date",
            "balance_sheet",
            "shares",
        ] {
            assert!(missing.contains(&json!(name)), "{name}");
        }
    }

    #[test]
    fn the_periods_add_up_to_the_year_so_far() {
        let one = json!({"revenue": "123456789012345678901.55", "profit": "10", "cash_flow": "5"});
        let two = json!({"revenue": "0.45", "profit": "-4", "cash_flow": "5"});
        let out = year_to_date_from_json(&json!({"year": 2026, "periods": [one, two]})).unwrap();
        assert_eq!(out["ytd_revenue"], "123456789012345678902.00");
        assert_eq!(out["ytd_profit"], "6.00");
        assert_eq!(out["periods_included"], 2);
        let flat = json!({"year": 2026, "revenue": "1", "profit": "2", "cash_flow": "3"});
        assert_eq!(
            year_to_date_from_json(&flat).unwrap()["ytd_cash_flow"],
            "3.00"
        );
        assert!(year_to_date_from_json(&json!({"year": 2026, "periods": []})).is_err());
        assert!(year_to_date_from_json(&json!({"year": 2026})).is_err());
    }

    #[test]
    fn the_tax_rate_is_the_one_of_the_books() {
        let mut asked = json!({"profit_before_tax": "1000", "income_tax_expense": "300"});
        let out = effective_tax_rate_from_json(&asked).unwrap();
        assert_eq!(out["effective_tax_rate"], "0.3000");
        assert_eq!(out["difference"], Value::Null);
        asked["standard_tax_rate"] = json!("0.25");
        assert_eq!(
            effective_tax_rate_from_json(&asked).unwrap()["difference"],
            "0.0500"
        );
        asked["profit_before_tax"] = json!("0");
        let out = effective_tax_rate_from_json(&asked).unwrap();
        assert_eq!(out["effective_tax_rate"], Value::Null);
    }
}

//! What a company has to work with from day to day: how long its money is tied up, what it is short of, and what it costs to
//! sell its invoices.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{above_zero, as_sent, from_zero_to, hundredths, read, text, Lines};
use vimbai_common::Money;

use crate::{days, days_in_year, minus, object, over, plus, share, shown};

/// How fast stock, customers and suppliers turn, and how long the money is away.
///
/// - the cycle is the days in stock and the days until customers pay, less the days until suppliers are paid. A company with
///   no stock has none of those days;
/// - `nwc` is the working capital without the cash;
/// - what was not sent is in `missing_figures`, and what needs it is null.
pub fn analyze_from_json(payload: &Value) -> Result<Value, String> {
    let mut lines = Lines::of(object(payload, "the figures")?);
    let current = lines.need("current_assets")?;
    let soon = lines.need("current_liabilities")?;
    let stock = lines.need("inventory")?;
    let cash = lines.need("cash")?;
    let owed_to_us = lines.need("accounts_receivable")?;
    let owed_by_us = lines.need("accounts_payable")?;
    let revenue = lines.need("revenue")?;
    let cogs = lines.need("cost_of_goods_sold")?;
    let year = days_in_year(lines.read("days_in_year")?)?;
    let [current, soon, stock, cash] = [&current, &soon, &stock, &cash].map(Option::as_ref);
    let [owed_to_us, owed_by_us, revenue, cogs] =
        [&owed_to_us, &owed_by_us, &revenue, &cogs].map(Option::as_ref);

    let working = minus(current, soon);
    let liquid = over(current, soon);
    let quick = over(minus(current, stock).as_ref(), soon);
    let operating = plus(
        days(stock, cogs, &year).as_ref(),
        days(owed_to_us, revenue, &year).as_ref(),
    );
    let cycle = minus(operating.as_ref(), days(owed_by_us, cogs, &year).as_ref());

    let mut recommendations = Vec::new();
    if liquid
        .as_ref()
        .is_some_and(|times| *times < hundredths(150))
    {
        recommendations.push("Current ratio below 1.5 - consider improving liquidity");
    }
    if cycle
        .as_ref()
        .is_some_and(|days| *days > Money::from_i64(90))
    {
        recommendations.push(
            "Cash conversion cycle is high - focus on reducing inventory and receivables days",
        );
    }
    if quick
        .as_ref()
        .is_some_and(|times| *times < Money::from_i64(1))
    {
        recommendations.push("Quick ratio below 1.0 - improve immediate liquidity position");
    }
    let sum = |amount: &Option<Money>| amount.as_ref().map(as_sent);
    Ok(json!({
        "company_id": lines.lines.get("company_id"),
        "metrics": {
            "current_ratio": shown(liquid, 4),
            "quick_ratio": shown(quick, 4),
            "cash_ratio": shown(over(cash, soon), 4),
            "working_capital": sum(&working),
            "nwc": sum(&minus(working.as_ref(), cash)),
            "operating_cycle_days": shown(operating, 2),
        },
        "cash_conversion_cycle": shown(cycle, 2),
        "working_capital_turnover": shown(over(revenue, working.as_ref()), 4),
        "receivables_turnover": shown(over(revenue, owed_to_us), 4),
        "payables_turnover": shown(over(cogs, owed_by_us), 4),
        "inventory_turnover": shown(over(cogs, stock), 4),
        "missing_figures": lines.missing,
        "recommendations": recommendations,
    }))
}

/// Whether a company has to borrow for its day to day work, and how much.
///
/// The advice has three steps: twice the current debts covered, and all of them without the stock; the debts covered; and not
/// covered. A company without current debts is on the first. The days are shown with one decimal place.
pub fn finance_from_json(payload: &Value) -> Result<Value, String> {
    let mut lines = Lines::of(object(payload, "the figures")?);
    let current = lines.need("current_assets")?;
    let soon = lines.need("current_liabilities")?;
    let stock = lines.need("inventory")?;
    let owed_to_us = lines.need("accounts_receivable")?;
    let owed_by_us = lines.need("accounts_payable")?;
    let revenue = lines.need("annual_revenue")?;
    let cogs = lines.need("cogs")?;
    let year = days_in_year(lines.read("days_in_year")?)?;

    let working = minus(current.as_ref(), soon.as_ref());
    let without_stock = minus(current.as_ref(), stock.as_ref());
    let dso = days(owed_to_us.as_ref(), revenue.as_ref(), &year);
    let dio = days(stock.as_ref(), cogs.as_ref(), &year);
    let dpo = days(owed_by_us.as_ref(), cogs.as_ref(), &year);
    let cycle = minus(plus(dso.as_ref(), dio.as_ref()).as_ref(), dpo.as_ref());
    let advice = match (&current, &soon, &without_stock) {
        (Some(have), Some(owe), _) if have < owe => {
            Some("Working capital deficit - immediate short-term financing recommended")
        }
        (Some(have), Some(owe), Some(quick)) => {
            if *have >= owe.times(&Money::from_i64(2)) && quick >= owe {
                Some("Strong working capital position - no immediate financing needed")
            } else {
                Some("Adequate but monitor - consider optimizing inventory and receivables")
            }
        }
        _ => None,
    };
    let need = working.as_ref().map(|left| left.negate().max_zero());
    Ok(json!({
        "company_id": lines.lines.get("company_id"),
        "period": lines.lines.get("period"),
        "working_capital": working.as_ref().map(as_sent),
        "current_ratio": shown(over(current.as_ref(), soon.as_ref()), 2),
        "quick_ratio": shown(over(without_stock.as_ref(), soon.as_ref()), 2),
        "cash_conversion_cycle": shown(cycle, 1),
        "dso": shown(dso, 1),
        "dio": shown(dio, 1),
        "dpo": shown(dpo, 1),
        "financing_need": need.as_ref().map(as_sent),
        "recommendation": advice,
        "missing_figures": lines.missing,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct FactoringRequest {
    invoice_amount: Money,
    advance_rate: Money,
    factor_fee_rate: Money,
    discount_rate: Money,
    #[serde(default)]
    days_until_paid: Option<Money>,
    #[serde(default)]
    days_in_year: Option<Money>,
}

/// What it costs to sell an invoice instead of waiting for it.
///
/// - the rates are parts of the invoice, from 0 to 1. `net_to_company` is what is paid at once less the fee; the discount is in
///   the cost and is taken when the customer pays;
/// - the cost for a year is of what is really lent, which is what was paid at once less the whole cost, over the days until the
///   customer pays: 60 unless they are sent. When the cost is as much as was paid at once there is no such rate.
pub fn factoring_from_json(payload: &Value) -> Result<Value, String> {
    let request: FactoringRequest = read(payload)?;
    above_zero(&request.invoice_amount, "invoice_amount")?;
    for (rate, name) in [
        (&request.advance_rate, "advance_rate"),
        (&request.factor_fee_rate, "factor_fee_rate"),
        (&request.discount_rate, "discount_rate"),
    ] {
        from_zero_to(rate, 1, name)?;
    }
    let year = days_in_year(request.days_in_year)?;
    let wait = request
        .days_until_paid
        .unwrap_or_else(|| Money::from_i64(60));
    above_zero(&wait, "days_until_paid")?;

    let part = |rate: &Money| request.invoice_amount.times(rate);
    let advance = part(&request.advance_rate);
    let fee = part(&request.factor_fee_rate);
    let discount = part(&request.discount_rate);
    let cost = fee.plus(&discount);
    let lent = advance.minus(&cost).times(&wait);
    let rate = share(Some(&cost.times(&year)), Some(&lent));
    Ok(json!({
        "invoice_amount": as_sent(&request.invoice_amount),
        "advance_amount": text(&advance, 2),
        "fee": text(&fee, 2),
        "discount": text(&discount, 2),
        "net_to_company": text(&advance.minus(&fee), 2),
        "total_cost": text(&cost, 2),
        "days_until_paid": as_sent(&wait),
        "effective_annual_rate": shown(rate, 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct OptimizeRequest {
    #[serde(default)]
    company_id: String,
    accounts_receivable: Money,
    accounts_payable: Money,
    inventory: Money,
    revenue: Money,
    purchases: Money,
    cogs: Money,
    #[serde(default)]
    days_analysis: Option<Money>,
}

/// Where the days can be shortened: more than 60 until customers pay, less than 45 until suppliers are paid, and more than 90
/// in stock.
///
/// Here the current assets are what customers owe and the stock, and the debts are what suppliers are owed. Revenue, purchases,
/// cost of sales and what suppliers are owed have to be above zero, and the answer to one that is not names it.
pub fn optimize_from_json(payload: &Value) -> Result<Value, String> {
    let request: OptimizeRequest = read(payload)?;
    for (amount, name) in [
        (&request.revenue, "revenue"),
        (&request.purchases, "purchases"),
        (&request.cogs, "cogs"),
        (&request.accounts_payable, "accounts_payable"),
    ] {
        above_zero(amount, name)?;
    }
    let span = request
        .days_analysis
        .unwrap_or_else(|| Money::from_i64(365));
    above_zero(&span, "days_analysis")?;
    let of = |balance: &Money, flow: &Money| balance.times(&span).over(flow);
    let dso = of(&request.accounts_receivable, &request.revenue);
    let dpo = of(&request.accounts_payable, &request.purchases);
    let dio = of(&request.inventory, &request.cogs);
    let have = request.accounts_receivable.plus(&request.inventory);
    let working = as_sent(&have.minus(&request.accounts_payable));
    let owe = &request.accounts_payable;
    Ok(json!({
        "company_id": request.company_id,
        "dso": text(&dso, 1),
        "dpo": text(&dpo, 1),
        "dio": text(&dio, 1),
        "cash_conversion_cycle": text(&dso.plus(&dio).minus(&dpo), 1),
        "working_capital": working,
        "net_working_capital": working,
        "current_ratio": text(&have.over(owe), 2),
        "quick_ratio": text(&request.accounts_receivable.over(owe), 2),
        "recommendations": {
            "DSO": if dso > Money::from_i64(60) {
                "Consider tighter credit policies, early payment discounts, or invoice factoring"
            } else {
                "DSO is within acceptable range"
            },
            "DPO": if dpo < Money::from_i64(45) {
                "Negotiate extended payment terms with suppliers to improve cash flow"
            } else {
                "DPO is well managed"
            },
            "DIO": if dio > Money::from_i64(90) {
                "Implement just-in-time inventory, review slow-moving stock, improve demand forecasting"
            } else {
                "Inventory turnover is satisfactory"
            },
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The payload with some of its fields changed.
    fn with(mut payload: Value, changes: Value) -> Value {
        for (name, value) in changes.as_object().unwrap() {
            payload[name] = value.clone();
        }
        payload
    }

    fn company() -> Value {
        json!({ "company_id": "c1", "current_assets": 500_000, "current_liabilities": 300_000, "inventory": 120_000,
                "cash": 50_000, "accounts_receivable": 200_000, "accounts_payable": 150_000, "revenue": 1_200_000,
                "cost_of_goods_sold": 900_000 })
    }

    #[test]
    fn how_long_the_money_is_away() {
        let out = analyze_from_json(&company()).unwrap();
        assert_eq!(
            out["metrics"],
            json!({ "current_ratio": "1.6667", "quick_ratio": "1.2667", "cash_ratio": "0.1667",
                    "working_capital": "200000.00", "nwc": "150000.00", "operating_cycle_days": "109.50" })
        );
        assert_eq!(out["cash_conversion_cycle"], "48.67");
        assert_eq!(out["working_capital_turnover"], "6.0000");
        assert_eq!(out["receivables_turnover"], "6.0000");
        assert_eq!(out["payables_turnover"], "6.0000");
        assert_eq!(out["inventory_turnover"], "7.5000");
        assert_eq!(out["recommendations"], json!([]));
        let slow = json!({ "current_assets": 100_000, "current_liabilities": 100_000, "inventory": 80_000,
                           "accounts_receivable": 400_000, "revenue": 500_000 });
        let out = analyze_from_json(&with(company(), slow)).unwrap();
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn no_stock_and_stock_that_was_not_sent_are_two_things() {
        let none = json!({ "inventory": 0, "accounts_receivable": 0, "accounts_payable": 0, "current_liabilities": 0 });
        let out = analyze_from_json(&with(company(), none)).unwrap();
        assert_eq!(out["cash_conversion_cycle"], "0.00");
        assert!(out["inventory_turnover"].is_null());
        assert!(out["metrics"]["current_ratio"].is_null());
        assert_eq!(out["recommendations"], json!([]));
        assert_eq!(out["working_capital_turnover"], "2.4000");
        let out = analyze_from_json(&with(company(), json!({ "inventory": null }))).unwrap();
        assert!(out["cash_conversion_cycle"].is_null());
        assert_eq!(out["missing_figures"], json!(["inventory"]));
    }

    #[test]
    fn what_a_company_is_short_of() {
        let company = json!({ "company_id": "c1", "period": "2026", "current_assets": 600_000,
            "current_liabilities": 300_000, "inventory": 150_000, "accounts_receivable": 200_000,
            "accounts_payable": 120_000, "annual_revenue": 1_200_000, "cogs": 900_000 });
        let out = finance_from_json(&company).unwrap();
        for (name, figure) in [
            ("working_capital", "300000.00"),
            ("current_ratio", "2.00"),
            ("quick_ratio", "1.50"),
            ("dso", "60.8"),
            ("dio", "60.8"),
            ("dpo", "48.7"),
            ("cash_conversion_cycle", "73.0"),
            ("financing_need", "0.00"),
        ] {
            assert_eq!(out[name], figure, "{name}");
        }
        let advice = |changes: Value| {
            let out = finance_from_json(&with(company.clone(), changes)).unwrap();
            (out["recommendation"].clone(), out["financing_need"].clone())
        };
        assert!(advice(json!({})).0.as_str().unwrap().starts_with("Strong"));
        assert!(advice(json!({ "current_liabilities": 0 }))
            .0
            .as_str()
            .unwrap()
            .starts_with("Strong"));
        assert!(advice(json!({ "current_assets": 400_000 }))
            .0
            .as_str()
            .unwrap()
            .starts_with("Adequate"));
        let (short, need) = advice(json!({ "current_assets": 200_000 }));
        assert!(short
            .as_str()
            .unwrap()
            .starts_with("Working capital deficit"));
        assert_eq!(need, "100000.00");
        assert!(advice(json!({ "current_assets": null })).0.is_null());
    }

    #[test]
    fn what_it_costs_to_sell_an_invoice() {
        let invoice = json!({ "invoice_amount": 100_000, "advance_rate": 0.8, "factor_fee_rate": 0.02,
                              "discount_rate": 0.01 });
        let out = factoring_from_json(&invoice).unwrap();
        assert_eq!(out["net_to_company"], "78000.00");
        assert_eq!(out["total_cost"], "3000.00");
        assert_eq!(out["effective_annual_rate"], "23.70");
        let sooner = with(invoice.clone(), json!({ "days_until_paid": 30 }));
        assert_eq!(
            factoring_from_json(&sooner).unwrap()["effective_annual_rate"],
            "47.40"
        );
        let dear = with(invoice.clone(), json!({ "advance_rate": 0.02 }));
        assert!(factoring_from_json(&dear).unwrap()["effective_annual_rate"].is_null());
        let wrong = with(invoice, json!({ "advance_rate": 80 }));
        assert!(factoring_from_json(&wrong)
            .unwrap_err()
            .contains("advance_rate"));
    }

    #[test]
    fn where_the_days_can_be_shortened() {
        let company = json!({ "company_id": "c1", "accounts_receivable": 300_000, "accounts_payable": 150_000,
            "inventory": 400_000, "revenue": 1_500_000, "purchases": 900_000, "cogs": 1_000_000 });
        let out = optimize_from_json(&company).unwrap();
        for (name, figure) in [
            ("dso", "73.0"),
            ("dio", "146.0"),
            ("dpo", "60.8"),
            ("cash_conversion_cycle", "158.2"),
            ("working_capital", "550000.00"),
            ("current_ratio", "4.67"),
            ("quick_ratio", "2.00"),
        ] {
            assert_eq!(out[name], figure, "{name}");
        }
        let advice =
            |out: &Value, of: &str| out["recommendations"][of].as_str().unwrap().to_string();
        assert!(advice(&out, "DSO").starts_with("Consider tighter credit"));
        assert!(advice(&out, "DIO").starts_with("Implement just-in-time"));
        assert_eq!(advice(&out, "DPO"), "DPO is well managed");
        let quick = json!({ "accounts_receivable": 100_000, "inventory": 100_000 });
        let out = optimize_from_json(&with(company.clone(), quick)).unwrap();
        assert!(advice(&out, "DSO").contains("acceptable range"));
        assert!(advice(&out, "DIO").contains("satisfactory"));
        for name in ["revenue", "purchases", "cogs", "accounts_payable"] {
            let mut none = company.clone();
            none[name] = json!(0);
            assert!(optimize_from_json(&none).unwrap_err().starts_with(name));
        }
    }
}

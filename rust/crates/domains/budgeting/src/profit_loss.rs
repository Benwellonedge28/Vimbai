#![forbid(unsafe_code)]
//! From what was sold to what is left, step by step, and how that compares with the period before.
//!
//! The margins are of what was sold, without other income. A loss is not taxed.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, from_zero_to, percent, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Period {
    company_id: String,
    #[serde(default)]
    fiscal_year_start: String,
    #[serde(default)]
    fiscal_year_end: String,
    revenue: Money,
    #[serde(default)]
    other_income: Money,
    #[serde(default)]
    cost_of_goods_sold: Money,
    #[serde(default)]
    operating_expenses: Money,
    #[serde(default)]
    depreciation: Money,
    #[serde(default)]
    interest_expense: Money,
    #[serde(default)]
    other_expenses: Money,
    /// A part of one: 0.25 is a quarter.
    tax_rate: Option<Money>,
}

struct Steps {
    gross: Money,
    before_depreciation: Money,
    operating: Money,
    before_tax: Money,
    /// Nothing when there is a profit and nobody said at what rate it is taxed.
    tax: Option<Money>,
    net: Option<Money>,
}

impl Period {
    /// Until 2026-12-27 other income was shown in the total and left out of the profit, and a rate nobody sent was a quarter.
    fn steps(&self) -> Result<Steps, String> {
        if let Some(rate) = &self.tax_rate {
            from_zero_to(rate, 1, "tax_rate")?;
        }
        let gross = self.revenue.minus(&self.cost_of_goods_sold);
        let before_depreciation = gross.minus(&self.operating_expenses);
        let operating = before_depreciation.minus(&self.depreciation);
        let before_tax = operating
            .plus(&self.other_income)
            .minus(&self.interest_expense)
            .minus(&self.other_expenses);
        let tax = if before_tax > Money::zero() {
            self.tax_rate
                .as_ref()
                .map(|rate| before_tax.times(rate).round(2))
        } else {
            Some(Money::zero())
        };
        let net = tax.as_ref().map(|tax| before_tax.minus(tax));
        Ok(Steps {
            gross,
            before_depreciation,
            operating,
            before_tax,
            tax,
            net,
        })
    }
}

fn missing(steps: &Steps) -> Vec<&'static str> {
    if steps.tax.is_none() {
        vec!["tax_rate"]
    } else {
        Vec::new()
    }
}

/// `profit-loss-account-service /prepare`.
pub fn profit_loss_prepare_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Period = read(payload)?;
    let steps = sent.steps()?;
    let margin =
        |of: Option<&Money>| text_or_null(of.and_then(|of| percent(of, &sent.revenue)).as_ref(), 2);
    Ok(json!({
        "company_id": sent.company_id,
        "period_start": sent.fiscal_year_start,
        "period_end": sent.fiscal_year_end,
        "revenue": as_sent(&sent.revenue),
        "other_income": as_sent(&sent.other_income),
        "total_revenue": as_sent(&sent.revenue.plus(&sent.other_income)),
        "cost_of_goods_sold": as_sent(&sent.cost_of_goods_sold),
        "gross_profit": text(&steps.gross, 2),
        "gross_margin": margin(Some(&steps.gross)),
        "operating_expenses": as_sent(&sent.operating_expenses),
        "depreciation": as_sent(&sent.depreciation),
        "operating_income": text(&steps.operating, 2),
        "operating_margin": margin(Some(&steps.operating)),
        "interest_expense": as_sent(&sent.interest_expense),
        "other_expenses": as_sent(&sent.other_expenses),
        "pretax_income": text(&steps.before_tax, 2),
        "tax_expense": text_or_null(steps.tax.as_ref(), 2),
        "net_income": text_or_null(steps.net.as_ref(), 2),
        "net_margin": margin(steps.net.as_ref()),
        "ebitda": text(&steps.before_depreciation, 2),
        "ebit": text(&steps.operating, 2),
        "missing_figures": missing(&steps),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Before {
    previous_revenue: Money,
    previous_net_income: Money,
}

/// `profit-loss-account-service /compare`.
///
/// The change is of the size of what was there before, so that coming out of a loss is a rise. There is none from nothing.
pub fn profit_loss_compare_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Period = read(payload)?;
    let before: Before = read(payload)?;
    let steps = sent.steps()?;
    let change = |now: &Money, before: &Money| percent(&now.minus(before), &before.abs());
    let income = steps
        .net
        .as_ref()
        .and_then(|net| change(net, &before.previous_net_income));
    Ok(json!({
        "company_id": sent.company_id,
        "revenue_change_pct": text_or_null(change(&sent.revenue, &before.previous_revenue).as_ref(), 2),
        "net_income_change_pct": text_or_null(income.as_ref(), 2),
        "current_revenue": as_sent(&sent.revenue),
        "previous_revenue": as_sent(&before.previous_revenue),
        "current_net_income": text_or_null(steps.net.as_ref(), 2),
        "previous_net_income": as_sent(&before.previous_net_income),
        "missing_figures": missing(&steps),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(change: Value) -> Value {
        let mut sent = json!({
            "company_id": "c1", "revenue": 900000, "other_income": 50000, "cost_of_goods_sold": 540000,
            "operating_expenses": 120000, "depreciation": 30000, "interest_expense": 20000, "other_expenses": 5000,
            "tax_rate": 0.25
        });
        for (name, value) in change.as_object().unwrap() {
            sent[name] = value.clone();
        }
        sent
    }

    fn ask(change: Value) -> Value {
        profit_loss_prepare_from_json(&sent(change)).unwrap()
    }

    #[test]
    fn step_by_step_to_what_is_left() {
        let answer = ask(json!({}));
        assert_eq!(answer["total_revenue"], json!("950000.00"));
        assert_eq!(answer["gross_profit"], json!("360000.00"));
        assert_eq!(answer["ebitda"], json!("240000.00"));
        assert_eq!(answer["ebit"], json!("210000.00"));
        assert_eq!(answer["pretax_income"], json!("235000.00"));
        assert_eq!(answer["tax_expense"], json!("58750.00"));
        assert_eq!(answer["net_income"], json!("176250.00"));
        assert_eq!(answer["net_margin"], json!("19.58"));
    }

    #[test]
    fn other_income_is_profit_and_no_part_of_the_gross_margin() {
        let without = ask(json!({"other_income": 0}));
        assert_eq!(without["pretax_income"], json!("185000.00"));
        assert_eq!(without["gross_margin"], json!("40.00"));
        assert_eq!(ask(json!({}))["gross_margin"], json!("40.00"));
    }

    #[test]
    fn a_loss_is_not_taxed_and_needs_no_rate() {
        let answer = ask(json!({"revenue": 100000, "tax_rate": null}));
        assert_eq!(answer["tax_expense"], json!("0.00"));
        assert_eq!(answer["net_income"], json!("-565000.00"));
        assert_eq!(answer["missing_figures"], json!([]));
    }

    #[test]
    fn a_rate_nobody_sent_is_named_and_not_guessed() {
        let answer = ask(json!({"tax_rate": null}));
        assert_eq!(answer["pretax_income"], json!("235000.00"));
        assert_eq!(answer["net_income"], Value::Null);
        assert_eq!(answer["missing_figures"], json!(["tax_rate"]));
        assert!(profit_loss_prepare_from_json(&sent(json!({"tax_rate": 25}))).is_err());
    }

    #[test]
    fn without_sales_there_is_no_margin() {
        assert_eq!(ask(json!({"revenue": 0}))["gross_margin"], Value::Null);
    }

    #[test]
    fn coming_out_of_a_loss_is_a_rise() {
        let compare = |revenue: i64, income: i64| {
            profit_loss_compare_from_json(&sent(
                json!({"previous_revenue": revenue, "previous_net_income": income}),
            ))
            .unwrap()
        };
        let answer = compare(800_000, -50_000);
        assert_eq!(answer["revenue_change_pct"], json!("12.50"));
        assert_eq!(answer["net_income_change_pct"], json!("452.50"));
        let from_nothing = compare(0, 0);
        assert_eq!(from_nothing["revenue_change_pct"], Value::Null);
        assert_eq!(from_nothing["net_income_change_pct"], Value::Null);
    }

    #[test]
    fn a_long_amount_keeps_every_digit() {
        let answer = ask(json!({
            "revenue": "123456789012345678901.55", "cost_of_goods_sold": "23456789012345678901.55", "other_income": 0,
            "operating_expenses": "10000000000000000000", "depreciation": 0, "interest_expense": 0, "other_expenses": 0
        }));
        assert_eq!(answer["net_income"], json!("67500000000000000000.00"));
    }

    #[test]
    fn a_figure_that_cannot_be_read_is_refused() {
        assert!(profit_loss_prepare_from_json(&sent(json!({"revenue": "not money"}))).is_err());
        assert!(profit_loss_compare_from_json(&sent(json!({}))).is_err());
    }
}

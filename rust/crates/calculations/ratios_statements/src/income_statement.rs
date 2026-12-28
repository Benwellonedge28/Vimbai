//! An income statement built up from the revenue to the profit for each share.

use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, from_zero_to, not_below_zero, text, Lines};
use vimbai_common::Money;

use crate::{minus, object, over, share, shown};

/// The statement.
///
/// - the gross profit and the margins are of the revenue alone. The other income comes after the profit from the work itself, so
///   it is taxed and it is in the profit;
/// - a loss is not taxed and earns nothing back;
/// - `revenue`, `cost_of_goods_sold`, `operating_expenses` and `tax_rate` are needed. One that was not sent is in
///   `missing_figures` and what needs it is null. The other lines are zero when they are not sent;
/// - without shares there is no profit for each: a number that was not sent is named as missing, and one of zero is not.
///
/// Until 2026-12-26 the other income was in the total revenue and was left out of the profit.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let mut lines = Lines::of(object(payload, "an income statement")?);
    let revenue = lines.need("revenue")?;
    let cogs = lines.need("cost_of_goods_sold")?;
    let running = lines.need("operating_expenses")?;
    let rate = lines.need("tax_rate")?;
    let shares = lines.need("shares_outstanding")?;
    let diluted = lines.need("diluted_shares")?;
    if let Some(rate) = &rate {
        from_zero_to(rate, 1, "tax_rate")?;
    }
    for (count, name) in [
        (&shares, "shares_outstanding"),
        (&diluted, "diluted_shares"),
    ] {
        if let Some(count) = count {
            not_below_zero(count, name)?;
        }
    }
    let or_none = |name: &str| lines.read(name).map(Option::unwrap_or_default);
    let other = or_none("other_income")?;
    let wear = or_none("depreciation")?.plus(&or_none("amortization")?);
    let interest = or_none("interest_expense")?;
    let more = or_none("other_expenses")?;

    let revenue = revenue.as_ref();
    let gross = minus(revenue, cogs.as_ref());
    let ebitda = minus(gross.as_ref(), running.as_ref());
    let operating = minus(ebitda.as_ref(), Some(&wear));
    let before_tax = operating
        .as_ref()
        .map(|profit| profit.plus(&other).minus(&interest).minus(&more));
    let tax = before_tax
        .as_ref()
        .zip(rate.as_ref())
        .map(|(profit, rate)| profit.max_zero().times(rate).round(2));
    let profit = minus(before_tax.as_ref(), tax.as_ref());

    let sum = |amount: &Option<Money>| amount.as_ref().map(as_sent);
    let margin = |amount: &Option<Money>| shown(share(amount.as_ref(), revenue), 2);
    Ok(json!({
        "company_id": lines.lines.get("company_id"),
        "fiscal_year": lines.lines.get("fiscal_year"),
        "revenue": revenue.map(as_sent),
        "other_income": as_sent(&other),
        "total_revenue": revenue.map(|revenue| as_sent(&revenue.plus(&other))),
        "cogs": sum(&cogs),
        "gross_profit": sum(&gross),
        "gross_margin": margin(&gross),
        "operating_expenses": sum(&running),
        "depreciation_amortization": as_sent(&wear),
        "operating_income": sum(&operating),
        "operating_margin": margin(&operating),
        "interest_expense": as_sent(&interest),
        "other_expenses": as_sent(&more),
        "pretax_income": sum(&before_tax),
        "tax_expense": tax.as_ref().map(|tax| text(tax, 2)),
        "net_income": sum(&profit),
        "net_margin": margin(&profit),
        "eps": shown(over(profit.as_ref(), shares.as_ref()), 4),
        "diluted_eps": shown(over(profit.as_ref(), diluted.as_ref()), 4),
        "ebitda": sum(&ebitda),
        "ebit": sum(&operating),
        "missing_figures": lines.missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year() -> Value {
        json!({
            "company_id": "c1", "fiscal_year": "2026", "revenue": 1_000_000, "other_income": 20_000,
            "cost_of_goods_sold": 600_000, "operating_expenses": 150_000, "depreciation": 40_000,
            "amortization": 10_000, "interest_expense": 30_000, "other_expenses": 5_000, "tax_rate": 0.25,
            "shares_outstanding": 100_000, "diluted_shares": 0
        })
    }

    #[test]
    fn from_the_revenue_to_the_profit() {
        let out = prepare_from_json(&year()).unwrap();
        for (line, amount) in [
            ("total_revenue", "1020000.00"),
            ("gross_profit", "400000.00"),
            ("gross_margin", "40.00"),
            ("ebitda", "250000.00"),
            ("depreciation_amortization", "50000.00"),
            ("operating_income", "200000.00"),
            ("ebit", "200000.00"),
            ("operating_margin", "20.00"),
            // the other income of 20,000 is in it
            ("pretax_income", "185000.00"),
            ("tax_expense", "46250.00"),
            ("net_income", "138750.00"),
            ("eps", "1.3875"),
        ] {
            assert_eq!(out[line], amount, "{line}");
        }
        assert!(out["diluted_eps"].is_null());
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn a_loss_is_not_taxed() {
        let mut asked = year();
        asked["operating_expenses"] = json!(500_000);
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(out["tax_expense"], "0.00");
        assert_eq!(out["net_income"], "-165000.00");
        assert_eq!(out["eps"], "-1.6500");
    }

    #[test]
    fn what_was_not_sent_is_named() {
        let out = prepare_from_json(&json!({ "revenue": 0, "cost_of_goods_sold": 0 })).unwrap();
        assert_eq!(out["gross_profit"], "0.00");
        assert!(out["gross_margin"].is_null());
        assert!(out["net_income"].is_null());
        assert_eq!(
            out["missing_figures"],
            json!([
                "operating_expenses",
                "tax_rate",
                "shares_outstanding",
                "diluted_shares"
            ])
        );
    }

    #[test]
    fn a_long_revenue_keeps_its_cent_and_a_bad_rate_is_refused() {
        let mut asked = year();
        asked["revenue"] = json!("123456789012345678901.25");
        let out = prepare_from_json(&asked).unwrap();
        assert_eq!(out["gross_profit"], "123456789012345078901.25");
        asked["tax_rate"] = json!(25);
        assert!(prepare_from_json(&asked).unwrap_err().contains("tax_rate"));
        asked["tax_rate"] = json!(0);
        asked["shares_outstanding"] = json!(-1);
        assert!(prepare_from_json(&asked).is_err());
        assert!(prepare_from_json(&json!([])).is_err());
    }
}

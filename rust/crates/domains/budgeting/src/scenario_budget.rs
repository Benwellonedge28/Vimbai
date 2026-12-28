#![forbid(unsafe_code)]
//! One budget three ways: as planned, when things go badly, and when they go well.
//!
//! The caller says how far sales and costs move in each case. Until 2026-12-27 costs were taken to fall by a tenth in the
//! bad case and to rise by a tenth in the good one, whatever the business; a shop that pays the same rent either way got a
//! profit in the bad year that it would never see.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{not_below_zero, percent, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Request {
    company_id: String,
    base_revenue: Money,
    base_expenses: Money,
    /// What the planned sales are multiplied by: 0.75 is a quarter less.
    worst_case_multiplier: Money,
    best_case_multiplier: Money,
    /// The same for the costs. 1 when they do not move with the sales.
    worst_case_expense_multiplier: Option<Money>,
    best_case_expense_multiplier: Option<Money>,
}

/// One case, and its profit when the costs are known.
fn case(name: &str, revenue: &Money, expenses: Option<Money>) -> (Value, Option<Money>) {
    let profit = expenses.as_ref().map(|expenses| revenue.minus(expenses));
    let margin = profit.as_ref().and_then(|profit| percent(profit, revenue));
    let shown = json!({
        "scenario": name,
        "revenue": text(revenue, 2),
        "expenses": text_or_null(expenses.as_ref(), 2),
        "profit": text_or_null(profit.as_ref(), 2),
        "profit_margin": text_or_null(margin.as_ref(), 2),
    });
    (shown, profit)
}

/// `scenario-budget-service /analyze`.
///
/// The risk is medium when the good and the bad profit are further apart than the planned one is large. It is never high.
pub fn scenario_budget_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Request = read(payload)?;
    not_below_zero(&sent.worst_case_multiplier, "worst_case_multiplier")?;
    not_below_zero(&sent.best_case_multiplier, "best_case_multiplier")?;
    let mut missing = Vec::new();
    for (name, times) in [
        (
            "worst_case_expense_multiplier",
            &sent.worst_case_expense_multiplier,
        ),
        (
            "best_case_expense_multiplier",
            &sent.best_case_expense_multiplier,
        ),
    ] {
        match times {
            Some(times) => not_below_zero(times, name)?,
            None => missing.push(name),
        }
    }
    let moved = |of: &Money, times: &Money| of.times(times).round(2);
    let costs = |times: &Option<Money>| {
        times
            .as_ref()
            .map(|times| moved(&sent.base_expenses, times))
    };
    let (worst, bad) = case(
        "Worst Case",
        &moved(&sent.base_revenue, &sent.worst_case_multiplier),
        costs(&sent.worst_case_expense_multiplier),
    );
    let (likely, planned) = case(
        "Most Likely",
        &sent.base_revenue,
        Some(sent.base_expenses.clone()),
    );
    let (best, good) = case(
        "Best Case",
        &moved(&sent.base_revenue, &sent.best_case_multiplier),
        costs(&sent.best_case_expense_multiplier),
    );
    let risk = bad.zip(good).zip(planned).map(|((bad, good), planned)| {
        if good.minus(&bad) > planned {
            "Medium risk - wide range between scenarios"
        } else {
            "Low risk"
        }
    });
    Ok(json!({
        "company_id": sent.company_id,
        "worst_case": worst,
        "most_likely": likely,
        "best_case": best,
        "risk_assessment": risk,
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(change: Value) -> Result<Value, String> {
        let mut sent = json!({
            "company_id": "acme", "base_revenue": "1000000", "base_expenses": "800000", "worst_case_multiplier": 0.75,
            "best_case_multiplier": 1.25, "worst_case_expense_multiplier": 0.9, "best_case_expense_multiplier": 1.1
        });
        for (name, value) in change.as_object().unwrap() {
            sent[name] = value.clone();
        }
        scenario_budget_from_json(&sent)
    }

    #[test]
    fn sales_and_costs_move_as_far_as_the_caller_says() {
        let answer = ask(json!({})).unwrap();
        assert_eq!(answer["worst_case"]["revenue"], json!("750000.00"));
        assert_eq!(answer["worst_case"]["expenses"], json!("720000.00"));
        assert_eq!(answer["worst_case"]["profit"], json!("30000.00"));
        assert_eq!(answer["best_case"]["profit"], json!("370000.00"));
        assert_eq!(answer["most_likely"]["profit"], json!("200000.00"));
        assert_eq!(answer["most_likely"]["profit_margin"], json!("20.00"));
        assert_eq!(
            answer["risk_assessment"],
            json!("Medium risk - wide range between scenarios")
        );
    }

    #[test]
    fn costs_that_stay_make_a_bad_year_a_loss() {
        let answer = ask(json!({"worst_case_expense_multiplier": 1})).unwrap();
        assert_eq!(answer["worst_case"]["expenses"], json!("800000.00"));
        assert_eq!(answer["worst_case"]["profit"], json!("-50000.00"));
        assert_eq!(answer["worst_case"]["profit_margin"], json!("-6.67"));
    }

    #[test]
    fn costs_nobody_spoke_of_are_named_and_not_guessed() {
        let answer = ask(json!({"best_case_expense_multiplier": null})).unwrap();
        assert_eq!(answer["best_case"]["revenue"], json!("1250000.00"));
        assert_eq!(answer["best_case"]["profit"], Value::Null);
        assert_eq!(answer["risk_assessment"], Value::Null);
        assert_eq!(
            answer["missing_figures"],
            json!(["best_case_expense_multiplier"])
        );
    }

    #[test]
    fn cases_close_together_are_a_low_risk() {
        let answer = ask(json!({
            "worst_case_multiplier": 0.99, "best_case_multiplier": 1.01, "worst_case_expense_multiplier": 1,
            "best_case_expense_multiplier": 1
        }));
        assert_eq!(answer.unwrap()["risk_assessment"], json!("Low risk"));
    }

    #[test]
    fn without_sales_there_is_no_margin() {
        let answer = ask(json!({"base_revenue": 0})).unwrap();
        assert_eq!(answer["most_likely"]["profit_margin"], Value::Null);
    }

    #[test]
    fn a_long_amount_keeps_every_digit() {
        let answer = ask(json!({
            "base_revenue": "123456789012345678901.55", "base_expenses": "100000000000000000000.45"
        }))
        .unwrap();
        assert_eq!(
            answer["most_likely"]["profit"],
            json!("23456789012345678901.10")
        );
        assert_eq!(
            answer["worst_case"]["revenue"],
            json!("92592591759259259176.16")
        );
    }

    #[test]
    fn a_figure_that_cannot_be_is_refused() {
        assert!(ask(json!({"base_revenue": "lots"})).is_err());
        assert!(ask(json!({"worst_case_multiplier": -1})).is_err());
    }
}

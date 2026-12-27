#![forbid(unsafe_code)]
//! budget-service: the master budget, what it is doing against actual, and the projections drawn from it.
//!
//! Variance is always actual less budget, so a negative variance is money not spent. For a cost line that is
//! favourable, which is why the analysis counts a negative variance as the favourable side and a positive one as
//! unfavourable. A line is watched when it is more than five percent away from its budget, and flagged as significant
//! at ten.
//!
//! * for a line of income it is the other way round: more than planned is favourable;
//! * an account without an actual has no variance, and then the budget as a whole has none;
//! * spending without a budget has no percentage, and always needs attention;
//! * a budget is on track while it is less than five percent out either way;
//! * a forecast starts from the latest period of the history. It grows by the rate that was sent, follows the factor of its
//!   quarter, and has a band of a tenth either way;
//! * a rolling forecast starts from the sales and the costs that were sent.
//!
//! Until 2026-12-27 a missing actual was 95 percent of the budget, the causes of a variance were the same two sentences for
//! every company, a forecast started from all the periods added together, and the rolling forecast from sales of a million.

use crate::figures::{amount, one, rounded};
use serde_json::{json, Value};

use vimbai_common::figures::{self, text_or_null};
use vimbai_common::Money;
use vimbai_store::read::{decimal, optional, refused, text};
use vimbai_store::StoreError;

fn five() -> Money {
    Money::parse("5").unwrap_or_else(|_| Money::zero())
}

fn ten() -> Money {
    Money::parse("10").unwrap_or_else(|_| Money::zero())
}

/// The variance in hundredths of the budget, and nothing when there is no budget to measure it by.
fn out_by(variance: &Money, budget: &Money) -> Option<Money> {
    figures::percent(variance, &budget.abs())
}

/// Whether a line is further out than so many hundredths. Money without a budget always is.
fn further_than(limit: &Money, variance: &Money, out: Option<&Money>) -> bool {
    match out {
        Some(out) => out.abs() > *limit,
        None => !variance.is_zero(),
    }
}

fn state(variance: &Money, out: Option<&Money>) -> &'static str {
    let on_track = match out {
        Some(out) => out.abs() < five(),
        None => variance.is_zero(),
    };
    if on_track {
        "on_track"
    } else {
        "attention_needed"
    }
}

/// Whether more than planned is good: `budget_type` says so, or the category when that was not sent.
fn is_income(line: &Value) -> bool {
    let kind = optional(line, "budget_type").unwrap_or_else(|| text(line, "category"));
    ["revenue", "income", "sales"].contains(&kind.trim().to_lowercase().as_str())
}

/// `POST /prepare`: the summary line above the detail.
pub fn prepare(payload: &Value) -> Result<Value, StoreError> {
    let revenue = amount(payload, "revenue", "0")?;
    let cogs = amount(payload, "cogs", "0")?;
    let opex = amount(payload, "opex", "0")?;
    let gross_profit = revenue.minus(&cogs);
    let ebitda = gross_profit.minus(&opex);

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "revenue": rounded(&revenue),
        "cogs": rounded(&cogs),
        "gross_profit": rounded(&gross_profit),
        "opex": rounded(&opex),
        "ebitda": rounded(&ebitda),
    }))
}

/// `POST /budget`: the account-level budget, with each account's variance.
pub fn create_budget(payload: &Value) -> Result<Value, StoreError> {
    let accounts = payload
        .get("accounts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut items = Vec::new();
    let mut missing = Vec::new();
    let mut total_budget = Money::zero();
    let mut total_actual = Money::zero();

    for account in &accounts {
        let budgeted = Money::parse(&decimal(account, "budgeted_amount", "0"))
            .map_err(|_| refused("budgeted_amount must be an amount"))?;
        let actual = if_sent(account, "actual_amount")?;
        if actual.is_none() {
            missing.push(format!("{}: actual_amount", text(account, "account_name")));
        }
        let variance = actual.as_ref().map(|actual| actual.minus(&budgeted));
        let out = variance
            .as_ref()
            .and_then(|variance| out_by(variance, &budgeted));

        items.push(json!({
            "account_id": text(account, "account_id"),
            "account_name": text(account, "account_name"),
            "category": text(account, "category"),
            "budgeted_amount": rounded(&budgeted),
            "actual_amount": text_or_null(actual.as_ref(), 2),
            "variance": text_or_null(variance.as_ref(), 2),
            "variance_percentage": text_or_null(out.as_ref(), 2),
        }));
        total_budget = total_budget.plus(&budgeted);
        total_actual = total_actual.plus(&actual.unwrap_or_default());
    }

    let total_actual = missing.is_empty().then_some(total_actual);
    let variance = total_actual
        .as_ref()
        .map(|actual| actual.minus(&total_budget));
    let out = variance
        .as_ref()
        .and_then(|variance| out_by(variance, &total_budget));

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "department_id": text(payload, "department_id"),
        "fiscal_year": payload.get("fiscal_year").cloned().unwrap_or(Value::Null),
        "period": text(payload, "period"),
        "total_budget": rounded(&total_budget),
        "total_actual": text_or_null(total_actual.as_ref(), 2),
        "total_variance": text_or_null(variance.as_ref(), 2),
        "variance_percentage": text_or_null(out.as_ref(), 2),
        "items": items,
        "status": variance.as_ref().map(|variance| state(variance, out.as_ref())),
        "missing_figures": missing,
    }))
}

/// `POST /monitor`: one line, measured.
pub fn monitor(payload: &Value) -> Result<Value, StoreError> {
    let budget = amount(payload, "budget", "0")?;
    let actual = amount(payload, "actual", "0")?;
    let variance = actual.minus(&budget);
    let out = out_by(&variance, &budget);

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "budget": rounded(&budget),
        "actual": rounded(&actual),
        "variance": rounded(&variance),
        "variance_pct": text_or_null(out.as_ref(), 2),
        "status": state(&variance, out.as_ref()),
    }))
}

/// `POST /analyze`: every line measured, the ones past ten percent lifted out, and what to do about them.
pub fn analyze(payload: &Value) -> Result<Value, StoreError> {
    let items = payload
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut analysis = Vec::new();
    let mut significant = Vec::new();
    let mut total_budget = Money::zero();
    let mut total_actual = Money::zero();

    for item in &items {
        let budget = Money::parse(&decimal(item, "budget", "0"))
            .map_err(|_| refused("budget must be an amount"))?;
        let actual = Money::parse(&decimal(item, "actual", "0"))
            .map_err(|_| refused("actual must be an amount"))?;
        let variance = actual.minus(&budget);
        let out = out_by(&variance, &budget);

        analysis.push(json!({
            "item_id": text(item, "item_id"),
            "item_name": text(item, "item_name"),
            "category": text(item, "category"),
            "budget": rounded(&budget),
            "actual": rounded(&actual),
            "variance": rounded(&variance),
            "variance_pct": text_or_null(out.as_ref(), 2),
            "favorable": if is_income(item) {
                variance > Money::zero()
            } else {
                variance.is_negative()
            },
        }));
        total_budget = total_budget.plus(&budget);
        total_actual = total_actual.plus(&actual);

        if further_than(&ten(), &variance, out.as_ref()) {
            significant.push(json!({
                "item": text(item, "item_name"),
                "variance": rounded(&variance),
                "variance_pct": text_or_null(out.as_ref(), 2),
            }));
        }
    }

    let total_variance = total_actual.minus(&total_budget);
    let total_out = out_by(&total_variance, &total_budget);

    let mut recommendations = Vec::new();
    if further_than(&five(), &total_variance, total_out.as_ref()) {
        recommendations.push("Overall budget variance exceeds 5% — investigate drivers");
    }
    if significant.len() > 5 {
        recommendations.push("Multiple significant variances — review exception items");
    }

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "period": text(payload, "period"),
        "variance_summary": {
            "total_budget": rounded(&total_budget),
            "total_actual": rounded(&total_actual),
            "total_variance": rounded(&total_variance),
            "variance_pct": text_or_null(total_out.as_ref(), 2),
            "cost_center": text(payload, "cost_center"),
        },
        "item_analysis": analysis,
        "significant_variances": significant,
        "recommendations": recommendations,
    }))
}

/// `POST /variance-analysis`: the two sides of the variance, what fell outside tolerance, and what to do when it went the wrong way.
///
/// A line whose actual was not sent is named in `missing_figures`. The comparison is then only a part of the budget, so it has no
/// totals: spending nobody read is not spending of nothing.
pub fn detailed_variance(payload: &Value) -> Result<Value, StoreError> {
    let results = payload
        .get("actual_results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let tolerance = Money::parse(&decimal(payload, "tolerance_percentage", "5"))
        .map_err(|_| refused("tolerance_percentage must be a rate"))?;

    let mut favorable = Money::zero();
    let mut unfavorable = Money::zero();
    let mut outside = Vec::new();
    let mut missing = Vec::new();
    let (mut less_income, mut more_cost) = (false, false);

    for item in &results {
        let budget = Money::parse(&decimal(item, "budget", "0"))
            .map_err(|_| refused("budget must be an amount"))?;
        let Some(actual) = if_sent(item, "actual")? else {
            missing.push(format!("{}: actual", line_name(item)));
            continue;
        };
        let variance = actual.minus(&budget);
        let out = out_by(&variance, &budget);

        let income = is_income(item);
        let worse = if income {
            variance.negate()
        } else {
            variance.clone()
        };
        if further_than(&tolerance, &variance, out.as_ref()) {
            outside.push(json!({
                "account_id": item.get("account_id").cloned().unwrap_or(Value::Null),
                "description": text(item, "description"),
                "budget": rounded(&budget),
                "actual": rounded(&actual),
                "variance": rounded(&variance),
                "variance_pct": text_or_null(out.as_ref(), 2),
                "favorable": worse.is_negative(),
            }));
        }

        if worse.is_negative() {
            favorable = favorable.plus(&worse.abs());
        } else {
            unfavorable = unfavorable.plus(&worse);
            less_income |= income && !worse.is_zero();
            more_cost |= !income && !worse.is_zero();
        }
    }

    // the net is the unfavourable side less the favourable one, so an underspend reads as a negative net
    let net = unfavorable.minus(&favorable);
    let whole = |total: &Money| text_or_null(missing.is_empty().then_some(total), 2);
    let mut actions = Vec::new();
    if less_income {
        actions.push("Review pricing strategy");
    }
    if more_cost {
        actions.push("Renegotiate supplier contracts");
        actions.push("Implement cost controls");
    }

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "budget_id": text(payload, "budget_id"),
        "total_variance": whole(&net),
        "favorable_variance": whole(&favorable),
        "unfavorable_variance": whole(&unfavorable),
        "tolerance_percentage": text_or_null(Some(&tolerance), 2),
        "items_outside_tolerance": outside,
        // only a person knows why, so this is what the caller wrote
        "root_causes": payload.get("root_causes").cloned().unwrap_or_else(|| json!({})),
        "corrective_actions": actions,
        "missing_figures": missing,
    }))
}

/// What a line is called in a message: its description, or its account when it has none.
fn line_name(line: &Value) -> String {
    optional(line, "description").unwrap_or_else(|| text(line, "account_id"))
}

/// A rate that was sent inside a group of them.
fn rate_in(payload: &Value, group: &str, key: &str) -> Result<Option<Money>, StoreError> {
    match payload.get(group).and_then(|rates| rates.get(key)) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => Money::from_json(value)
            .map(Some)
            .map_err(|_| refused(&format!("{group}.{key} must be a rate"))),
    }
}

/// An amount that may be missing, sent as text or as a number.
fn if_sent(payload: &Value, key: &str) -> Result<Option<Money>, StoreError> {
    match payload.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
        Some(value) => Money::from_json(value)
            .map(Some)
            .map_err(|_| refused(&format!("{key} must be an amount"))),
    }
}

fn needed(payload: &Value, key: &str) -> Result<Money, StoreError> {
    if_sent(payload, key)?.ok_or_else(|| refused(&format!("{key} is needed")))
}

fn tenths(value: &Money, how_many: i64) -> Money {
    value
        .times(&Money::from_i64(how_many))
        .over(&Money::from_i64(10))
}

/// How many periods to look ahead. An answer has a line for each.
fn periods_ahead(payload: &Value, key: &str, otherwise: i64) -> Result<i64, StoreError> {
    let ahead = payload
        .get(key)
        .and_then(Value::as_i64)
        .unwrap_or(otherwise);
    if (0..=1200).contains(&ahead) {
        Ok(ahead)
    } else {
        Err(refused(&format!("{key} has to be from 0 to 1200")))
    }
}

/// `POST /forecast`: growth on the latest period, bent by the quarter's seasonal factor.
pub fn forecast(payload: &Value) -> Result<Value, StoreError> {
    let periods = periods_ahead(payload, "periods", 0)?;
    let latest = payload
        .get("historical_data")
        .and_then(Value::as_array)
        .and_then(|history| history.last())
        .ok_or_else(|| refused("historical_data is needed"))?;
    let latest = needed(latest, "value")?;
    let growth = rate_in(payload, "growth_rates", "default")?
        .ok_or_else(|| refused("growth_rates.default is needed"))?;

    let mut grown = latest;
    let mut projections = Vec::new();
    let mut intervals = Vec::new();
    for period in 1..=periods {
        grown = grown.times(&one().plus(&growth)).round(30);
        // three periods to a quarter, and after the fourth the first again
        let quarter = format!("Q{}", (period - 1) / 3 % 4 + 1);
        let seasonal = rate_in(payload, "seasonal_factors", &quarter)?.unwrap_or_else(one);
        let projected = grown.times(&seasonal).round(2);
        projections.push(json!({
            "period": period,
            "projected_value": rounded(&projected),
            "growth_rate": growth.to_fixed(6),
            "seasonal_factor": seasonal.to_fixed(6),
        }));
        intervals.push(json!({
            "period": period,
            "lower": rounded(&tenths(&projected, 9)),
            "upper": rounded(&tenths(&projected, 11)),
        }));
    }

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "forecast_method": optional(payload, "forecast_method").unwrap_or_else(|| "growth_rate".to_string()),
        "periods_forecast": periods,
        "projections": projections,
        "confidence_intervals": intervals,
        // nobody knows how good a forecast is before the period has passed
        "accuracy_score": null,
    }))
}

/// `POST /rolling-forecast`: the sales and costs of today carried forward, and what better and worse would look like.
///
/// `revenue_change` and `expense_change` are how far the other two cases are from this one, as parts of one. Without both
/// there is only this one.
pub fn rolling_forecast(payload: &Value) -> Result<Value, StoreError> {
    let forward = periods_ahead(payload, "forward_periods", 12)?;
    let today = text(payload, "today");
    if today.is_empty() {
        return Err(refused("today must be an ISO date"));
    }
    let base = needed(payload, "base_revenue")?;
    let growth = one().plus(&needed(payload, "revenue_growth")?);
    let cost_growth = one().plus(&needed(payload, "expense_growth")?);
    let mut revenue = base.clone();
    let mut expenses = needed(payload, "base_expenses")?;

    let mut missing = Vec::new();
    let mut change = |key: &'static str| -> Result<Option<Money>, StoreError> {
        let part = if_sent(payload, key)?;
        match &part {
            Some(part) => figures::from_zero_to(part, 1, key).map_err(|why| refused(&why))?,
            None => missing.push(key),
        }
        Ok(part)
    };
    let (of_revenue, of_expenses) = (change("revenue_change")?, change("expense_change")?);
    let changes = of_revenue.zip(of_expenses);

    let line = |period: i64, revenue: &Money, expenses: &Money| {
        let (revenue, expenses) = (revenue.round(2), expenses.round(2));
        json!({
            "period": period,
            "revenue": rounded(&revenue),
            "expenses": rounded(&expenses),
            "profit": rounded(&revenue.minus(&expenses)),
        })
    };
    let (mut as_now, mut better, mut worse) = (Vec::new(), Vec::new(), Vec::new());
    for period in 1..=forward {
        revenue = revenue.times(&growth).round(30);
        expenses = expenses.times(&cost_growth).round(30);
        as_now.push(line(period, &revenue, &expenses));
        if let Some((of_revenue, of_expenses)) = &changes {
            let (more, less) = (revenue.times(of_revenue), expenses.times(of_expenses));
            better.push(line(period, &revenue.plus(&more), &expenses.minus(&less)));
            worse.push(line(period, &revenue.minus(&more), &expenses.plus(&less)));
        }
    }

    Ok(json!({
        "company_id": text(payload, "company_id"),
        "forecast_id": format!("RF-{}", today.replace('-', "")),
        "base_actual": rounded(&base),
        "forward_projections": as_now,
        "scenarios": {
            "base": as_now,
            "optimistic": changes.is_some().then_some(better),
            "pessimistic": changes.is_some().then_some(worse),
        },
        "recommended_scenario": "base",
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prepared_summary_walks_from_revenue_to_ebitda() {
        let answer = prepare(&json!({"company_id": "c-1", "revenue": "1000000",
                                     "cogs": "600000", "opex": "250000"}))
        .expect("prepared");
        assert_eq!(answer["gross_profit"], json!("400000.00"));
        assert_eq!(answer["ebitda"], json!("150000.00"));
    }

    #[test]
    fn an_account_without_an_actual_has_no_variance() {
        let answer = create_budget(&json!({
            "company_id": "c-1",
            "accounts": [
                {"account_name": "Rent", "budgeted_amount": "2000", "actual_amount": 1900},
                {"account_name": "Power", "budgeted_amount": "500"}
            ]
        }))
        .expect("budgeted");
        assert_eq!(answer["items"][0]["variance"], json!("-100.00"));
        assert_eq!(answer["items"][0]["variance_percentage"], json!("-5.00"));
        assert_eq!(answer["items"][1]["actual_amount"], Value::Null);
        assert_eq!(answer["total_budget"], json!("2500.00"));
        assert_eq!(answer["total_actual"], Value::Null);
        assert_eq!(answer["status"], Value::Null);
        assert_eq!(answer["missing_figures"], json!(["Power: actual_amount"]));
    }

    #[test]
    fn a_budget_inside_five_percent_is_on_track() {
        let answer = create_budget(&json!({
            "company_id": "c-1",
            "accounts": [{"account_name": "Rent", "budgeted_amount": "2000", "actual_amount": "1980"}]
        }))
        .expect("budgeted");
        assert_eq!(answer["status"], json!("on_track"));
        assert_eq!(answer["total_variance"], json!("-20.00"));
    }

    #[test]
    fn spending_without_a_budget_has_no_percentage_and_needs_attention() {
        let answer = monitor(&json!({"company_id": "c-1", "budget": "0", "actual": "500"}))
            .expect("monitored");
        assert_eq!(answer["variance_pct"], Value::Null);
        assert_eq!(answer["variance"], json!("500.00"));
        assert_eq!(answer["status"], json!("attention_needed"));
        let answer = detailed_variance(&json!({"actual_results": [{"budget": 0, "actual": 5}]}))
            .expect("analysed");
        assert_eq!(
            answer["items_outside_tolerance"].as_array().unwrap().len(),
            1
        );
    }

    #[test]
    fn more_income_than_planned_is_favourable() {
        let answer = detailed_variance(&json!({"actual_results": [
            {"account_id": "sales", "budget_type": "revenue", "budget": 1000, "actual": 1200},
            {"account_id": "rent", "budget_type": "expense", "budget": 1000, "actual": 1050}
        ]}))
        .expect("analysed");
        assert_eq!(answer["favorable_variance"], json!("200.00"));
        assert_eq!(answer["unfavorable_variance"], json!("50.00"));
        assert_eq!(answer["total_variance"], json!("-150.00"));
        assert_eq!(answer["root_causes"], json!({}));
        let answer =
            analyze(&json!({"items": [{"category": "Revenue", "budget": 10, "actual": 9}]}))
                .expect("analysed");
        assert_eq!(answer["item_analysis"][0]["favorable"], json!(false));
    }

    #[test]
    fn a_line_nobody_read_is_named_and_takes_the_totals_with_it() {
        let answer = detailed_variance(&json!({"actual_results": [
            {"account_id": "6100", "description": "Rent", "budget": 40, "actual": "0"},
            {"account_id": "6200", "description": "Power", "budget": 60, "actual": null}
        ]}))
        .expect("analysed");
        // nothing was spent on rent, and that is a figure; nobody knows about power
        let outside = answer["items_outside_tolerance"].as_array().unwrap();
        assert_eq!(outside.len(), 1);
        assert_eq!(outside[0]["variance"], json!("-40.00"));
        assert_eq!(outside[0]["favorable"], json!(true));
        assert_eq!(answer["missing_figures"], json!(["Power: actual"]));
        for total in [
            "total_variance",
            "favorable_variance",
            "unfavorable_variance",
        ] {
            assert_eq!(answer[total], Value::Null, "{total}");
        }
        assert_eq!(answer["tolerance_percentage"], json!("5.00"));
        assert!(
            detailed_variance(&json!({"actual_results": [{"budget": 1, "actual": "lots"}]}))
                .is_err()
        );
    }

    #[test]
    fn less_income_than_planned_is_unfavourable_line_by_line() {
        let answer = detailed_variance(&json!({"actual_results": [
            {"account_id": "4000", "budget_type": "revenue", "budget": 1000, "actual": 800}
        ]}))
        .expect("analysed");
        assert_eq!(
            answer["items_outside_tolerance"][0]["favorable"],
            json!(false)
        );
        assert_eq!(answer["unfavorable_variance"], json!("200.00"));
        assert_eq!(answer["missing_figures"], json!([]));
    }

    #[test]
    fn a_line_more_than_ten_percent_out_is_lifted_out_as_significant() {
        let answer = analyze(&json!({
            "company_id": "c-1", "period": "Q1",
            "items": [
                {"item_id": "i-1", "item_name": "Travel", "category": "opex", "budget": "1000", "actual": "1300"},
                {"item_id": "i-2", "item_name": "Power", "category": "opex", "budget": "1000", "actual": "1050"}
            ]
        }))
        .expect("analysed");
        assert_eq!(answer["significant_variances"].as_array().unwrap().len(), 1);
        assert_eq!(answer["significant_variances"][0]["item"], json!("Travel"));
        assert_eq!(answer["item_analysis"][1]["favorable"], json!(false));
        // 350 over 2000 is 17.5%, past five, so the standing advice is offered
        assert_eq!(answer["recommendations"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn an_underspend_is_favourable_and_the_net_reports_it_as_negative() {
        let answer = detailed_variance(&json!({
            "company_id": "c-1", "budget_id": "b-1", "tolerance_percentage": 5,
            "actual_results": [
                {"account_id": "a-1", "budget": "1000", "actual": "900"},
                {"account_id": "a-2", "budget": "1000", "actual": "1100"}
            ]
        }))
        .expect("analysed");
        assert_eq!(answer["favorable_variance"], json!("100.00"));
        assert_eq!(answer["unfavorable_variance"], json!("100.00"));
        assert_eq!(answer["total_variance"], json!("0.00"));
        assert_eq!(
            answer["items_outside_tolerance"].as_array().unwrap().len(),
            2
        );
        assert_eq!(answer["corrective_actions"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_forecast_grows_from_the_latest_period() {
        let answer = forecast(&json!({
            "company_id": "c-1", "periods": 2, "growth_rates": {"default": 0.03},
            "historical_data": [{"value": "100"}, {"value": "200"}]
        }))
        .expect("forecast");
        assert_eq!(answer["projections"][0]["projected_value"], json!("206.00"));
        assert_eq!(answer["projections"][1]["projected_value"], json!("212.18"));
        assert_eq!(answer["confidence_intervals"][1]["lower"], json!("190.96"));
        assert_eq!(answer["projections"][0]["growth_rate"], json!("0.030000"));
        assert_eq!(answer["accuracy_score"], Value::Null);
    }

    #[test]
    fn a_forecast_without_a_history_or_a_rate_is_refused() {
        assert!(forecast(&json!({"periods": 1, "growth_rates": {"default": 0}})).is_err());
        assert!(forecast(&json!({"periods": 1, "historical_data": [{"value": 1}]})).is_err());
    }

    #[test]
    fn a_seasonal_factor_lands_on_the_quarter_its_period_falls_in() {
        let answer = forecast(&json!({
            "company_id": "c-1", "periods": 4,
            "historical_data": [{"value": "1000"}],
            "growth_rates": {"default": 0},
            "seasonal_factors": {"Q1": 1.2, "Q2": 0.8}
        }))
        .expect("forecast");
        // period 4 is the first of Q2
        assert_eq!(
            answer["projections"][0]["projected_value"],
            json!("1200.00")
        );
        assert_eq!(answer["projections"][3]["projected_value"], json!("800.00"));
    }

    #[test]
    fn a_rolling_forecast_starts_from_what_was_sent() {
        let answer = rolling_forecast(&json!({
            "company_id": "c-1", "forward_periods": 2, "today": "2026-11-13", "base_revenue": 1000, "base_expenses": 700,
            "revenue_growth": 0.05, "expense_growth": 0.03, "revenue_change": 0.1, "expense_change": 0.05
        }))
        .expect("forecast");
        assert_eq!(answer["forecast_id"], json!("RF-20261113"));
        assert_eq!(answer["base_actual"], json!("1000.00"));
        let cases = &answer["scenarios"];
        assert_eq!(cases["base"][1]["revenue"], json!("1102.50"));
        assert_eq!(cases["base"][1]["expenses"], json!("742.63"));
        assert_eq!(cases["base"][1]["profit"], json!("359.87"));
        assert_eq!(cases["optimistic"][0]["revenue"], json!("1155.00"));
        assert_eq!(cases["pessimistic"][0]["expenses"], json!("757.05"));
    }

    #[test]
    fn a_rolling_forecast_guesses_nothing() {
        let mut sent = json!({
            "forward_periods": 1, "today": "2026-11-13", "base_revenue": 1000, "base_expenses": 700, "revenue_growth": 0,
            "expense_growth": 0
        });
        let answer = rolling_forecast(&sent).expect("forecast");
        assert_eq!(answer["scenarios"]["optimistic"], Value::Null);
        assert_eq!(
            answer["missing_figures"],
            json!(["revenue_change", "expense_change"])
        );
        sent["base_revenue"] = Value::Null;
        assert!(rolling_forecast(&sent).is_err());
    }

    #[test]
    fn a_rolling_forecast_without_a_date_is_refused_rather_than_dated_by_the_clock() {
        assert!(rolling_forecast(&json!({"company_id": "c-1"})).is_err());
    }
}

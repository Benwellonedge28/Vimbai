//! What money costs, what later money is worth now, and what a project returns.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, not_below_zero, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;
use vimbai_market_risk::growth::{e_to, logarithm};

use crate::appraisal::recovered;
use crate::time_value::{all_today, annuity, factor, periods};
use crate::valuation::weighted_cost;

fn hundred() -> Money {
    Money::from_i64(100)
}

/// A rate with its sign, as people read it.
fn percentage(rate: &Money) -> String {
    format!("{}%", rate.times(&hundred()).to_fixed(2))
}

#[derive(Debug, Clone, Deserialize)]
struct CostRequest {
    interest_rate: Money,
    #[serde(default)]
    risk_premium: Money,
}

/// A rate and what is added to it for the risk.
pub fn cost_of_capital_from_json(payload: &Value) -> Result<Value, String> {
    let request: CostRequest = read(payload)?;
    let total = request.interest_rate.plus(&request.risk_premium);
    Ok(json!({
        "base_rate": as_sent(&request.interest_rate),
        "risk_premium": as_sent(&request.risk_premium),
        "total_cost_of_capital": as_sent(&total),
        "as_percentage": percentage(&total),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct CostPercentRequest {
    interest_rate_percent: Money,
    #[serde(default)]
    risk_premium_percent: Money,
}

/// The same with both as percentages.
pub fn cost_of_capital_percent_from_json(payload: &Value) -> Result<Value, String> {
    let request: CostPercentRequest = read(payload)?;
    let total = request
        .interest_rate_percent
        .plus(&request.risk_premium_percent);
    Ok(json!({
        "interest_rate_percent": as_sent(&request.interest_rate_percent),
        "risk_premium_percent": as_sent(&request.risk_premium_percent),
        "total_rate_decimal": as_sent(&total.over(&hundred())),
        "total_rate_percent": as_sent(&total),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct WaccRequest {
    #[serde(default)]
    equity_value: Money,
    #[serde(default)]
    cost_of_equity: Money,
    #[serde(default)]
    debt_value: Money,
    #[serde(default)]
    cost_of_debt: Money,
    #[serde(default)]
    tax_rate: Money,
}

/// What own and borrowed money cost together. `tax_rate` is a percentage here, 25 for a quarter.
///
/// Without any money in the company the answer has an `error` in it, as it always had.
pub fn wacc_from_json(payload: &Value) -> Result<Value, String> {
    let request: WaccRequest = read(payload)?;
    let (equity, debt) = (&request.equity_value, &request.debt_value);
    not_below_zero(equity, "equity_value")?;
    not_below_zero(debt, "debt_value")?;
    from_zero_to(&request.tax_rate, 100, "tax_rate")?;
    let kept = hundred().minus(&request.tax_rate).over(&hundred());
    let after_tax = request.cost_of_debt.times(&kept);
    let Some(cost) = weighted_cost(equity, &request.cost_of_equity, debt, &after_tax) else {
        return Ok(json!({ "error": "Total capital cannot be zero" }));
    };
    let total = equity.plus(debt);
    Ok(json!({
        "equity_value": as_sent(equity),
        "debt_value": as_sent(debt),
        "total_capital": as_sent(&total),
        "cost_of_equity": as_sent(&request.cost_of_equity),
        "cost_of_debt": as_sent(&request.cost_of_debt),
        "after_tax_cost_debt": as_sent(&after_tax),
        "equity_weight": text(&equity.over(&total), 6),
        "debt_weight": text(&debt.over(&total), 6),
        "wacc": text(&cost, 6),
        "wacc_percent": percentage(&cost),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct GrowthRequest {
    #[serde(alias = "principal")]
    present_value: Money,
    #[serde(alias = "amount_after")]
    future_value: Money,
    years: Money,
}

/// By what part of the first amount it grew each year.
pub fn simple_rate_from_json(payload: &Value) -> Result<Value, String> {
    let request: GrowthRequest = read(payload)?;
    let (before, after, years) = (
        &request.present_value,
        &request.future_value,
        &request.years,
    );
    let Some(rate) = ratio(&after.minus(before), &before.times(years)) else {
        return Ok(json!({ "error": "Years and principal must be positive" }));
    };
    Ok(json!({
        "principal": as_sent(before),
        "amount_after": as_sent(after),
        "years": as_sent(years),
        "simple_rate": text(&rate, 6),
        "rate_percent": percentage(&rate),
    }))
}

/// By what part of itself it grew each year, when each year starts from the last.
pub fn compound_rate_from_json(payload: &Value) -> Result<Value, String> {
    let request: GrowthRequest = read(payload)?;
    let (before, after, years) = (
        &request.present_value,
        &request.future_value,
        &request.years,
    );
    if before.is_zero() || years.is_zero() {
        return Ok(json!({ "error": "Years and present value must be positive" }));
    }
    above_zero(before, "present_value")?;
    above_zero(after, "future_value")?;
    above_zero(years, "years")?;
    let each = logarithm(&after.over(before), 30)?.over(years).round(30);
    let rate = e_to(&each, 30)?.minus(&Money::from_i64(1));
    Ok(json!({
        "present_value": as_sent(before),
        "future_value": as_sent(after),
        "years": as_sent(years),
        "compound_rate": text(&rate, 6),
        "rate_percent": percentage(&rate),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct FactorRequest {
    rate: Option<Money>,
    rate_percent: Option<Money>,
    years: Money,
}

impl FactorRequest {
    /// The rate as a part of one, and the fields that repeat what was sent.
    fn rate(&self) -> Result<(Money, Value), String> {
        match (&self.rate, &self.rate_percent) {
            (Some(rate), None) => Ok((rate.clone(), json!({ "rate": as_sent(rate) }))),
            (None, Some(sent)) => {
                let rate = sent.over(&hundred());
                let shown =
                    json!({ "rate_percent": as_sent(sent), "rate_decimal": as_sent(&rate) });
                Ok((rate, shown))
            }
            _ => Err("either rate or rate_percent is needed".to_string()),
        }
    }
}

/// What 1 so many years from now is worth today: `{rate, years}` or `{rate_percent, years}`.
pub fn discount_factor_from_json(payload: &Value) -> Result<Value, String> {
    let request: FactorRequest = read(payload)?;
    let (rate, mut out) = request.rate()?;
    let years = periods(&request.years, "years")?;
    out["years"] = json!(years);
    out["discount_factor"] = text(&factor(&rate, years)?, 6);
    Ok(out)
}

/// What 1 at the end of each of so many years is worth today: `{rate, years}` or `{rate_percent, years}`.
pub fn annuity_factor_from_json(payload: &Value) -> Result<Value, String> {
    let request: FactorRequest = read(payload)?;
    let (rate, mut out) = request.rate()?;
    let years = periods(&request.years, "years")?;
    let worth = annuity(&rate, years)?.to_fixed(6);
    let shown = rate.to_every_place();
    out["formula"] = json!(if rate.is_zero() {
        format!("{years} x 1 = {worth}")
    } else {
        format!("[1 - 1/(1+{shown})^{years}]/{shown} = {worth}")
    });
    out["years"] = json!(years);
    out["annuity_factor"] = json!(worth);
    Ok(out)
}

#[derive(Debug, Clone, Deserialize)]
struct TableRequest {
    base_rate: Money,
    years: Vec<Money>,
}

/// The factor of one rate for several years: `{base_rate, years: [..]}`.
pub fn factor_table_from_json(payload: &Value) -> Result<Value, String> {
    let request: TableRequest = read(payload)?;
    let mut factors = Vec::with_capacity(request.years.len());
    for year in &request.years {
        let year = periods(year, "years")?;
        factors.push(
            json!({ "year": year, "discount_factor": text(&factor(&request.base_rate, year)?, 6) }),
        );
    }
    Ok(json!({ "rate": as_sent(&request.base_rate), "factors": factors }))
}

#[derive(Debug, Clone, Deserialize)]
struct RangeRequest {
    rate_start: Money,
    rate_end: Money,
    rate_step: Money,
    years: Money,
}

/// The factor of several rates for one number of years, from the first rate to the last, both counted: `{rate_start, rate_end,
/// rate_step, years}`. There are 1,000 at most.
pub fn factor_range_from_json(payload: &Value) -> Result<Value, String> {
    let request: RangeRequest = read(payload)?;
    above_zero(&request.rate_step, "rate_step")?;
    let years = periods(&request.years, "years")?;
    let mut factors = Vec::new();
    let mut rate = request.rate_start;
    while rate <= request.rate_end {
        if factors.len() == 1_000 {
            return Err("a table has 1000 rates at most".to_string());
        }
        factors.push(
            json!({ "rate": as_sent(&rate), "discount_factor": text(&factor(&rate, years)?, 6) }),
        );
        rate = rate.plus(&request.rate_step);
    }
    Ok(json!({ "years": years, "factors": factors }))
}

#[derive(Debug, Clone, Deserialize)]
struct PaybackRequest {
    initial_investment: Money,
    cash_flows: Vec<Money>,
    discount_rate: Money,
}

/// When a project has given back what it cost, counting later money for less. The rows stop at that year.
pub fn discounted_payback_from_json(payload: &Value) -> Result<Value, String> {
    let request: PaybackRequest = read(payload)?;
    let cost = &request.initial_investment;
    above_zero(cost, "initial_investment")?;
    let today = all_today(&request.cash_flows, &request.discount_rate)?;
    let found = recovered(cost, &today);
    let shown = found.as_ref().map_or(today.len(), |(_, year)| *year);
    let mut so_far = Money::zero();
    let mut rows = Vec::with_capacity(shown);
    for (year, (flow, worth)) in (1..).zip(request.cash_flows.iter().zip(&today).take(shown)) {
        so_far = so_far.plus(worth);
        rows.push(json!({
            "year": year,
            "cash_flow": as_sent(flow),
            "discount_factor": text(&factor(&request.discount_rate, year)?, 4),
            "present_value": text(worth, 2),
            "cumulative_pv": text(&so_far, 2),
        }));
    }
    let mut out = json!({
        "initial_investment": as_sent(cost),
        "discount_rate": as_sent(&request.discount_rate),
        "discounted_cash_flow_schedule": rows,
        "discounted_payback_period": text_or_null(found.as_ref().map(|(time, _)| time), 2),
        "payback_achieved_in_year": found.as_ref().map(|(_, year)| year),
    });
    if found.is_some() {
        out["note"] =
            json!("More conservative than simple payback as it considers time value of money");
    } else {
        out["total_pv_of_cash_flows"] = text(&so_far, 2);
        out["message"] = json!("Discounted payback not achieved within given period");
    }
    Ok(out)
}

/// What a project makes in a year on average, over the capital that is in it on average, in hundredths. The capital goes from what was
/// paid down to what is left at the end, so it is half of both together.
fn average_return(profit: &Money, paid: &Money, left: &Money) -> (Money, Option<Money>) {
    let capital = paid.plus(left).over(&Money::from_i64(2));
    let rate = percent(profit, &capital).filter(|_| capital > Money::zero());
    (capital, rate)
}

#[derive(Debug, Clone, Deserialize)]
struct ReturnRequest {
    initial_investment: Money,
    #[serde(default)]
    residual_value: Money,
    total_profits: Money,
    years: Money,
}

/// What a project returns by its profits: `{initial_investment, residual_value, total_profits, years}`.
pub fn accounting_return_from_json(payload: &Value) -> Result<Value, String> {
    let request: ReturnRequest = read(payload)?;
    above_zero(&request.years, "years")?;
    let profit = request.total_profits.over(&request.years);
    let (capital, rate) = average_return(
        &profit,
        &request.initial_investment,
        &request.residual_value,
    );
    Ok(json!({
        "initial_investment": as_sent(&request.initial_investment),
        "residual_value": as_sent(&request.residual_value),
        "total_profits": as_sent(&request.total_profits),
        "years": as_sent(&request.years),
        "average_annual_profit": text(&profit, 2),
        "average_investment": text(&capital, 2),
        "arr_percentage": text_or_null(rate.as_ref(), 2),
        "arr_decimal": text_or_null(rate.map(|rate| rate.over(&hundred())).as_ref(), 4),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct ProfitsRequest {
    #[serde(default)]
    name: Option<String>,
    initial_investment: Money,
    #[serde(default)]
    residual_value: Money,
    #[serde(default)]
    annual_profits: Vec<Money>,
}

/// The same from the profit of each year: `{annual_profits: [..], initial_investment, residual_value}`.
pub fn return_from_profits_from_json(payload: &Value) -> Result<Value, String> {
    let request: ProfitsRequest = read(payload)?;
    let total = Money::sum(&request.annual_profits);
    let years = request.annual_profits.len();
    let profit =
        ratio(&total, &Money::from_u64(years as u64)).ok_or("annual_profits is required")?;
    let (capital, rate) = average_return(
        &profit,
        &request.initial_investment,
        &request.residual_value,
    );
    Ok(json!({
        "annual_profits": request.annual_profits.iter().map(as_sent).collect::<Vec<_>>(),
        "number_of_years": years,
        "total_profits": as_sent(&total),
        "average_annual_profit": text(&profit, 2),
        "initial_investment": as_sent(&request.initial_investment),
        "residual_value": as_sent(&request.residual_value),
        "average_investment": text(&capital, 2),
        "arr_percentage": text_or_null(rate.as_ref(), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct CompareRequest {
    projects: Vec<ProfitsRequest>,
}

/// Several projects, the highest return first and then in the order they came: `{projects: [..]}`.
///
/// One without profits or without capital has no return. It is named in `not_ranked`.
pub fn compare_returns_from_json(payload: &Value) -> Result<Value, String> {
    let request: CompareRequest = read(payload)?;
    let (mut ranked, mut not_ranked) = (Vec::new(), Vec::new());
    for project in &request.projects {
        let name = project.name.as_deref().unwrap_or("Unknown");
        let count = Money::from_u64(project.annual_profits.len() as u64);
        let found = ratio(&Money::sum(&project.annual_profits), &count).and_then(|profit| {
            let (capital, rate) = average_return(
                &profit,
                &project.initial_investment,
                &project.residual_value,
            );
            Some((rate?, profit, capital))
        });
        match found {
            Some((rate, profit, capital)) => ranked.push((rate, name, profit, capital)),
            None => not_ranked.push(name),
        }
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    let rows: Vec<Value> = ranked
        .iter()
        .map(|(rate, name, profit, capital)| {
            json!({
                "name": name,
                "average_annual_profit": text(profit, 2),
                "average_capital": text(capital, 2),
                "arr_percentage": text(rate, 2),
            })
        })
        .collect();
    Ok(json!({
        "project_comparison": rows,
        "recommended_project": ranked.first().map(|best| best.1),
        "not_ranked": not_ranked,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct DecisionRequest {
    arr: Money,
    target_return: Money,
}

/// Whether a return is above the one that is asked for: `{arr, target_return}`.
pub fn return_decision_from_json(payload: &Value) -> Result<Value, String> {
    let request: DecisionRequest = read(payload)?;
    let decision = match request.arr.cmp(&request.target_return) {
        std::cmp::Ordering::Greater => "Accept",
        std::cmp::Ordering::Less => "Reject",
        std::cmp::Ordering::Equal => "Indifferent",
    };
    Ok(json!({
        "calculated_arr": as_sent(&request.arr),
        "target_return": as_sent(&request.target_return),
        "decision": decision,
        "difference": as_sent(&request.arr.minus(&request.target_return)),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct AverageProfitRequest {
    total_profits: Money,
    years: Money,
}

/// What a year makes on average: `{total_profits, years}`.
pub fn average_profit_from_json(payload: &Value) -> Result<Value, String> {
    let request: AverageProfitRequest = read(payload)?;
    above_zero(&request.years, "years")?;
    Ok(json!({
        "total_profits": as_sent(&request.total_profits),
        "years": as_sent(&request.years),
        "average_annual_profit": text(&request.total_profits.over(&request.years), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct AverageCapitalRequest {
    initial_investment: Money,
    #[serde(default)]
    residual_value: Money,
}

/// What is in a project on average: `{initial_investment, residual_value}`.
pub fn average_capital_from_json(payload: &Value) -> Result<Value, String> {
    let request: AverageCapitalRequest = read(payload)?;
    let (capital, _) = average_return(
        &Money::zero(),
        &request.initial_investment,
        &request.residual_value,
    );
    Ok(json!({
        "initial_investment": as_sent(&request.initial_investment),
        "residual_value": as_sent(&request.residual_value),
        "average_capital": text(&capital, 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_money_costs() {
        let cost =
            cost_of_capital_from_json(&json!({ "interest_rate": 0.1, "risk_premium": 0.05 }))
                .unwrap();
        assert_eq!(
            (&cost["total_cost_of_capital"], &cost["as_percentage"]),
            (&json!("0.15"), &json!("15.00%"))
        );
        let cost = cost_of_capital_percent_from_json(
            &json!({ "interest_rate_percent": 8, "risk_premium_percent": 3 }),
        )
        .unwrap();
        assert_eq!(
            (&cost["total_rate_decimal"], &cost["total_rate_percent"]),
            (&json!("0.11"), &json!("11.00"))
        );
        let asked = json!({ "equity_value": 500, "cost_of_equity": 0.12, "debt_value": 200, "cost_of_debt": 0.08, "tax_rate": 25 });
        let out = wacc_from_json(&asked).unwrap();
        assert_eq!(
            (
                &out["after_tax_cost_debt"],
                &out["wacc"],
                &out["wacc_percent"]
            ),
            (&json!("0.06"), &json!("0.102857"), &json!("10.29%"))
        );
        assert_eq!(
            wacc_from_json(&json!({})).unwrap()["error"],
            "Total capital cannot be zero"
        );
        assert!(wacc_from_json(&json!({ "equity_value": 1, "tax_rate": 101 })).is_err());
    }

    #[test]
    fn how_fast_money_grew() {
        let simple = |before: i64| {
            simple_rate_from_json(&json!({ "principal": before, "amount_after": 1150, "years": 3 }))
                .unwrap()
        };
        assert_eq!(
            (&simple(1000)["simple_rate"], &simple(1000)["rate_percent"]),
            (&json!("0.050000"), &json!("5.00%"))
        );
        assert!(simple(0)["error"].is_string());
        let compound = |before: i64, after: &str| {
            compound_rate_from_json(
                &json!({ "present_value": before, "future_value": after, "years": 5 }),
            )
        };
        assert_eq!(
            compound(1000, "1610.51").unwrap()["compound_rate"],
            "0.100000"
        );
        assert_eq!(compound(1000, "1610.51").unwrap()["rate_percent"], "10.00%");
        assert!(compound(0, "1").unwrap()["error"].is_string());
        assert!(compound(1000, "-1").is_err());
    }

    #[test]
    fn factors_for_years_and_rates() {
        let one = discount_factor_from_json(&json!({ "rate": 0.1, "years": 5 })).unwrap();
        assert_eq!(
            one,
            json!({ "rate": "0.10", "years": 5, "discount_factor": "0.620921" })
        );
        let same = discount_factor_from_json(&json!({ "rate_percent": 10, "years": 5 })).unwrap();
        assert_eq!(same["discount_factor"], one["discount_factor"]);
        assert_eq!(same["rate_decimal"], "0.10");
        assert!(discount_factor_from_json(&json!({ "years": 5 })).is_err());
        assert!(discount_factor_from_json(&json!({ "rate": 0.1, "years": -1 })).is_err());
        let each =
            |rate: &str| annuity_factor_from_json(&json!({ "rate": rate, "years": 3 })).unwrap();
        assert_eq!(each("0.1")["annuity_factor"], "2.486852");
        assert_eq!(each("0.1")["formula"], "[1 - 1/(1+0.10)^3]/0.10 = 2.486852");
        assert_eq!(each("0")["annuity_factor"], "3.000000");
        let table = factor_table_from_json(&json!({ "base_rate": 0.1, "years": [1, 3] })).unwrap();
        assert_eq!(
            table["factors"][1],
            json!({ "year": 3, "discount_factor": "0.751315" })
        );
    }

    #[test]
    fn a_table_of_rates_has_its_last_one_and_an_end() {
        let asked = |step: &str, end: &str| {
            factor_range_from_json(
                &json!({ "rate_start": 0, "rate_end": end, "rate_step": step, "years": 1 }),
            )
        };
        let three = asked("0.1", "0.3").unwrap();
        assert_eq!(three["factors"].as_array().unwrap().len(), 4);
        assert_eq!(
            three["factors"][3],
            json!({ "rate": "0.30", "discount_factor": "0.769231" })
        );
        assert!(asked("0", "0.3").is_err());
        assert_eq!(
            asked("0.001", "0.999").unwrap()["factors"]
                .as_array()
                .unwrap()
                .len(),
            1_000
        );
        assert!(asked("0.001", "1").is_err());
    }

    #[test]
    fn when_later_money_has_paid_it_back() {
        let asked = |flows: &[i64]| {
            discounted_payback_from_json(
                &json!({ "initial_investment": 150, "cash_flows": flows, "discount_rate": 0.1 }),
            )
            .unwrap()
        };
        let out = asked(&[110, 121, 5]);
        assert_eq!(out["discounted_payback_period"], "1.50");
        assert_eq!(out["payback_achieved_in_year"], 2);
        assert_eq!(
            out["discounted_cash_flow_schedule"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            out["discounted_cash_flow_schedule"][1]["cumulative_pv"],
            "200.00"
        );
        let never = asked(&[110]);
        assert!(
            never["discounted_payback_period"].is_null()
                && never["payback_achieved_in_year"].is_null()
        );
        assert_eq!(never["total_pv_of_cash_flows"], "100.00");
    }

    #[test]
    fn what_a_project_returns_by_its_profits() {
        let asked = json!({ "initial_investment": 200_000, "residual_value": 20_000, "total_profits": 250_000, "years": 5 });
        let out = accounting_return_from_json(&asked).unwrap();
        assert_eq!(
            (&out["average_annual_profit"], &out["average_investment"]),
            (&json!("50000.00"), &json!("110000.00"))
        );
        assert_eq!(
            (&out["arr_percentage"], &out["arr_decimal"]),
            (&json!("45.45"), &json!("0.4545"))
        );
        let each = return_from_profits_from_json(
            &json!({ "annual_profits": [10, 20], "initial_investment": 100 }),
        )
        .unwrap();
        assert_eq!(
            (&each["total_profits"], &each["arr_percentage"]),
            (&json!("30.00"), &json!("30.00"))
        );
        assert!(return_from_profits_from_json(&json!({ "initial_investment": 100 })).is_err());
        assert_eq!(
            average_profit_from_json(&json!({ "total_profits": 10, "years": 4 })).unwrap()
                ["average_annual_profit"],
            "2.50"
        );
        assert_eq!(
            average_capital_from_json(&json!({ "initial_investment": 10, "residual_value": 5 }))
                .unwrap()["average_capital"],
            "7.50"
        );
    }

    #[test]
    fn projects_by_their_return() {
        let project = |name: &str, cost: i64, profits: &[i64]| json!({ "name": name, "initial_investment": cost, "annual_profits": profits });
        let out = compare_returns_from_json(&json!({ "projects": [project("A", 100, &[30]), project("B", 100, &[40]), project("C", 100, &[]), project("D", 0, &[9])] })).unwrap();
        assert_eq!(out["recommended_project"], "B");
        assert_eq!(out["project_comparison"][1]["arr_percentage"], "60.00");
        assert_eq!(out["not_ranked"], json!(["C", "D"]));
    }

    #[test]
    fn above_below_or_the_same() {
        let decided = |arr: i64| {
            return_decision_from_json(&json!({ "arr": arr, "target_return": 12 })).unwrap()
        };
        assert_eq!(
            (&decided(15)["decision"], &decided(15)["difference"]),
            (&json!("Accept"), &json!("3.00"))
        );
        assert_eq!(
            (&decided(9)["decision"], &decided(12)["decision"]),
            (&json!("Reject"), &json!("Indifferent"))
        );
    }
}

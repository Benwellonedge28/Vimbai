//! A cash forecast day by day, added up to weeks and months, with how fast the cash goes and how long it lasts.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, ratio, read, text, text_or_null};

/// A hundred years. A longer forecast is refused, so that one request cannot use up the machine.
const MOST_DAYS: i64 = 36_525;

#[derive(Debug, Clone, Deserialize)]
pub struct CashFlowItem {
    #[serde(default)]
    pub category: String,
    pub amount: Money,
    /// `daily`, `weekly`, `monthly` or `annual`.
    pub frequency: String,
}

impl CashFlowItem {
    /// How many days there are between two payments. A month is 30 days, as in the monthly totals.
    fn every(&self) -> Result<i64, String> {
        match self.frequency.as_str() {
            "daily" => Ok(1),
            "weekly" => Ok(7),
            "monthly" => Ok(30),
            "annual" => Ok(365),
            other => Err(format!(
                "frequency {other:?} of {:?}: use daily, weekly, monthly or annual",
                self.category
            )),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CashFlowForecastRequest {
    #[serde(default)]
    pub company_id: String,
    pub starting_cash: Money,
    #[serde(default)]
    pub inflows: Vec<CashFlowItem>,
    #[serde(default)]
    pub outflows: Vec<CashFlowItem>,
    pub forecast_period_days: i64,
}

struct Day {
    inflow: Money,
    outflow: Money,
    cash: Money,
}

/// Each payment falls on day 1 and then after every period: a weekly one on day 1, 8, 15 and so on.
///
/// - the weeks have 7 days and the months 30, and the last one can be shorter;
/// - the cash lasts for as many days as it covers the average outflow, without counting on anything coming in. Without an
///   outflow there is no such number;
/// - the good scenario ends with 20% more cash and 20% less need, the bad one with 30% less cash and 30% more need.
///
/// Until 2026-12-26 a monthly or annual payment, such as rent, was left out without a word, and the good scenario of a
/// company in debt had more debt than the bad one.
pub fn forecast_cash_flow(req: &CashFlowForecastRequest) -> Result<Value, String> {
    if !(0..=MOST_DAYS).contains(&req.forecast_period_days) {
        return Err(format!(
            "forecast_period_days must be from 0 to {MOST_DAYS}"
        ));
    }
    let with_days = |items: &[CashFlowItem]| -> Result<Vec<(i64, Money)>, String> {
        let one = |item: &CashFlowItem| Ok((item.every()?, item.amount.clone()));
        items.iter().map(one).collect()
    };
    let (inflows, outflows) = (with_days(&req.inflows)?, with_days(&req.outflows)?);
    let due = |items: &[(i64, Money)], day: i64| {
        let falls = items.iter().filter(|(every, _)| day % every == 0);
        Money::sum(falls.map(|(_, amount)| amount))
    };

    let mut days = Vec::new();
    let mut cash = req.starting_cash.clone();
    let mut least = cash.clone();
    let mut spent = Money::zero();
    for day in 0..req.forecast_period_days {
        let (inflow, outflow) = (due(&inflows, day), due(&outflows, day));
        cash = cash.plus(&inflow).minus(&outflow);
        spent = spent.plus(&outflow);
        if cash < least {
            least = cash.clone();
        }
        days.push(Day {
            inflow,
            outflow,
            cash: cash.clone(),
        });
    }
    let need = least.negate().max_zero();
    let burn = spent.over(&Money::from_i64(req.forecast_period_days));
    let lasts = ratio(&req.starting_cash, &burn);

    let better = |amount: &Money, by: i64| amount.plus(&amount.abs().times(&hundredths(by)));
    let scenario = |cash_by: i64, need_by: i64| {
        json!({
            "ending_cash": text(&better(&cash, cash_by), 2),
            "peak_need": text(&better(&need, need_by), 2),
        })
    };
    let daily: Vec<Value> = days
        .iter()
        .enumerate()
        .map(|(place, day)| {
            json!({
                "day": place + 1,
                "inflow": text(&day.inflow, 2),
                "outflow": text(&day.outflow, 2),
                "net_flow": text(&day.inflow.minus(&day.outflow), 2),
                "ending_cash": text(&day.cash, 2),
            })
        })
        .collect();
    Ok(json!({
        "company_id": req.company_id,
        "period_days": req.forecast_period_days,
        "daily_forecasts": daily,
        "weekly_summary": added_up(&days, 7, "week"),
        "monthly_summary": added_up(&days, 30, "month"),
        "ending_cash": text(&cash, 2),
        "peak_cash_needed": text(&need, 2),
        "min_cash_balance": text(&least, 2),
        "cash_burn_rate": text(&burn, 2),
        "runway_days": text_or_null(lasts.as_ref(), 2),
        "scenarios": {
            "base": scenario(0, 0),
            "optimistic": scenario(20, -20),
            "pessimistic": scenario(-30, 30),
        },
    }))
}

fn added_up(days: &[Day], size: usize, name: &str) -> Vec<Value> {
    days.chunks(size)
        .enumerate()
        .map(|(place, days)| {
            json!({
                name: place + 1,
                "total_inflow": text(&Money::sum(days.iter().map(|day| &day.inflow)), 2),
                "total_outflow": text(&Money::sum(days.iter().map(|day| &day.outflow)), 2),
                "ending_cash": text_or_null(days.last().map(|day| &day.cash), 2),
            })
        })
        .collect()
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    forecast_cash_flow(&read(payload)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(starting_cash: &str, inflows: Value, outflows: Value) -> Value {
        json!({
            "company_id": "c1", "starting_cash": starting_cash, "forecast_period_days": 40,
            "inflows": inflows, "outflows": outflows,
        })
    }

    fn item(amount: &str, frequency: &str) -> Value {
        json!({ "category": "ops", "amount": amount, "frequency": frequency })
    }

    #[test]
    fn every_payment_falls_on_the_first_day_and_after_each_period() {
        let inflows = json!([item("5000", "daily"), item("20000", "weekly")]);
        let outflows = json!([
            item("6000", "daily"),
            item("50000", "monthly"),
            item("7", "annual")
        ]);
        let out = from_json(&asked("100000", inflows, outflows)).unwrap();
        let day = |number: usize| &out["daily_forecasts"][number - 1];
        assert_eq!(day(1)["inflow"], "25000.00");
        assert_eq!(day(1)["outflow"], "56007.00");
        assert_eq!(day(7)["inflow"], "5000.00");
        assert_eq!(day(8)["inflow"], "25000.00");
        assert_eq!(day(30)["outflow"], "6000.00");
        assert_eq!(day(31)["outflow"], "56000.00");
        // 40 days of 5,000, 6 weeks of 20,000; 40 days of 6,000, two months of rent and one yearly payment
        assert_eq!(out["ending_cash"], "79993.00");
        assert_eq!(out["cash_burn_rate"], "8500.18");
    }

    #[test]
    fn weeks_and_months_are_added_up_and_the_last_can_be_shorter() {
        let out = from_json(&asked("0", json!([item("0.105", "daily")]), json!([]))).unwrap();
        let weeks = out["weekly_summary"].as_array().unwrap();
        assert_eq!(weeks.len(), 6);
        // seven times 0.105, not seven times a rounded 0.10
        assert_eq!(weeks[0]["total_inflow"], "0.74");
        assert_eq!(weeks[5]["week"], 6);
        assert_eq!(weeks[5]["total_inflow"], "0.52");
        assert_eq!(out["monthly_summary"][1]["month"], 2);
        assert_eq!(out["monthly_summary"][1]["ending_cash"], "4.20");
        assert!(out["runway_days"].is_null());
    }

    #[test]
    fn the_good_scenario_is_better_even_in_debt() {
        let out = from_json(&asked("10000", json!([]), json!([item("500", "daily")]))).unwrap();
        assert_eq!(out["ending_cash"], "-10000.00");
        assert_eq!(out["peak_cash_needed"], "10000.00");
        assert_eq!(out["runway_days"], "20.00");
        assert_eq!(out["scenarios"]["optimistic"]["ending_cash"], "-8000.00");
        assert_eq!(out["scenarios"]["optimistic"]["peak_need"], "8000.00");
        assert_eq!(out["scenarios"]["pessimistic"]["ending_cash"], "-13000.00");
        assert_eq!(out["scenarios"]["pessimistic"]["peak_need"], "13000.00");
    }

    #[test]
    fn a_payment_that_cannot_be_placed_is_refused() {
        let why = from_json(&asked("0", json!([item("1", "fortnightly")]), json!([]))).unwrap_err();
        assert!(why.contains("fortnightly") && why.contains("ops"));
        let mut long = asked("0", json!([]), json!([]));
        long["forecast_period_days"] = json!(36_526);
        assert!(from_json(&long).is_err());
    }
}

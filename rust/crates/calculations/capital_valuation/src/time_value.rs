//! What money is worth at another time.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{above_zero, as_sent, not_below_zero, read, text};
use vimbai_common::Money;

/// The most periods an amount is moved over: a hundred years of months.
pub const MOST_PERIODS: u32 = 1_200;

/// The digits a growth over many periods is kept to. A rate of four places is exact for fifty periods, and after that the first
/// digit that is wrong is far behind any cent.
const DIGITS: u64 = 200;

/// A number of periods, whole and no more than a hundred years of months.
pub fn periods(of: &Money, name: &str) -> Result<u32, String> {
    not_below_zero(of, name)?;
    let most = Money::from_u64(u64::from(MOST_PERIODS));
    if *of > most || of.truncate() != *of {
        return Err(format!(
            "{name} has to be a whole number up to {MOST_PERIODS}"
        ));
    }
    of.to_fixed(0)
        .parse()
        .map_err(|_| format!("{name} has to be a whole number"))
}

/// What 1 becomes in one period. A rate of -1 leaves nothing, and there is no way back from that.
pub fn growth(rate: &Money) -> Result<Money, String> {
    // more places than this do not change a cent, and would only make the sums long
    let growth = Money::from_i64(1).plus(rate).round(34);
    if growth <= Money::zero() {
        return Err("a rate has to be above -1".to_string());
    }
    Ok(growth)
}

/// What 1 becomes in so many periods, exactly.
pub fn grown(rate: &Money, periods: u32) -> Result<Money, String> {
    if periods > MOST_PERIODS {
        return Err(format!("at most {MOST_PERIODS} periods can be counted"));
    }
    Ok(growth(rate)?.pow(periods))
}

/// What an amount so many periods from now is worth today.
pub fn worth_today(amount: &Money, rate: &Money, periods: u32) -> Result<Money, String> {
    Ok(amount.over(&grown(rate, periods)?))
}

/// What 1 so many periods from now is worth today.
pub fn factor(rate: &Money, periods: u32) -> Result<Money, String> {
    worth_today(&Money::from_i64(1), rate, periods)
}

/// What each flow is worth today. The first comes one period from now.
pub fn all_today(flows: &[Money], rate: &Money) -> Result<Vec<Money>, String> {
    if flows.len() > MOST_PERIODS as usize {
        return Err(format!("at most {MOST_PERIODS} periods can be counted"));
    }
    let growth = growth(rate)?;
    let mut so_far = Money::from_i64(1);
    Ok(flows
        .iter()
        .map(|flow| {
            so_far = so_far.times(&growth).at_most_digits(DIGITS);
            flow.over(&so_far)
        })
        .collect())
}

/// What 1 paid at the end of every period is worth today.
pub fn annuity(rate: &Money, periods: u32) -> Result<Money, String> {
    if rate.is_zero() {
        return Ok(Money::from_u64(u64::from(periods)));
    }
    let grown = grown(rate, periods)?;
    Ok(grown.minus(&Money::from_i64(1)).over(&grown.times(rate)))
}

#[derive(Debug, Clone, Deserialize)]
struct AmountRequest {
    #[serde(alias = "principal", alias = "future_value", alias = "payment")]
    amount: Money,
    rate: Money,
    years: Money,
    #[serde(default)]
    compounding: Option<String>,
}

/// What an amount grows to: `{principal, rate, years, compounding}`.
///
/// The interest is added `annually` unless the caller says `quarterly` or `monthly`. Any other word is refused. Until 2026-12-26
/// it counted as annually without telling.
pub fn future_value_from_json(payload: &Value) -> Result<Value, String> {
    let request: AmountRequest = read(payload)?;
    let compounding = request.compounding.as_deref().unwrap_or("annually");
    let times = match compounding {
        "annually" | "annual" => 1,
        "quarterly" => 4,
        "monthly" => 12,
        other => {
            return Err(format!(
                "compounding is annually, quarterly or monthly, not {other}"
            ))
        }
    };
    let years = periods(&request.years, "years")?;
    let grown = grown(
        &request.rate.over(&Money::from_i64(times)),
        years * times as u32,
    )?;
    let after = request.amount.times(&grown);
    Ok(json!({
        "principal": as_sent(&request.amount),
        "rate": as_sent(&request.rate),
        "years": years,
        "compounding": compounding,
        "future_value": text(&after, 2),
        "interest_earned": text(&after.minus(&request.amount), 2),
    }))
}

/// What an amount in the future is worth today: `{future_value, rate, years}`.
pub fn present_value_from_json(payload: &Value) -> Result<Value, String> {
    let request: AmountRequest = read(payload)?;
    let years = periods(&request.years, "years")?;
    Ok(json!({
        "future_value": as_sent(&request.amount),
        "rate": as_sent(&request.rate),
        "years": years,
        "discount_factor": text(&factor(&request.rate, years)?, 6),
        "present_value": text(&worth_today(&request.amount, &request.rate, years)?, 2),
    }))
}

/// Interest that earns no interest itself: `{principal, rate, years}`. Half a year is 0.5.
pub fn simple_interest_from_json(payload: &Value) -> Result<Value, String> {
    let request: AmountRequest = read(payload)?;
    not_below_zero(&request.years, "years")?;
    let interest = request.amount.times(&request.rate).times(&request.years);
    Ok(json!({
        "principal": as_sent(&request.amount),
        "rate": as_sent(&request.rate),
        "years": as_sent(&request.years),
        "simple_interest": text(&interest, 2),
        "total_amount": text(&request.amount.plus(&interest), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct NominalRequest {
    nominal_rate: Money,
    compounding_per_year: Money,
}

/// What a rate comes to in a year when the interest is added several times: `{nominal_rate, compounding_per_year}`.
pub fn effective_rate_from_json(payload: &Value) -> Result<Value, String> {
    let request: NominalRequest = read(payload)?;
    above_zero(&request.compounding_per_year, "compounding_per_year")?;
    let times = periods(&request.compounding_per_year, "compounding_per_year")?;
    let each = request.nominal_rate.over(&request.compounding_per_year);
    let effective = grown(&each, times)?.minus(&Money::from_i64(1));
    Ok(json!({
        "nominal_rate": as_sent(&request.nominal_rate),
        "compounding_per_year": times,
        "effective_annual_rate": text(&effective, 6),
        "effective_rate_percent": text(&effective.times(&Money::from_i64(100)), 2),
    }))
}

/// The same amount at the end of every year, what it is worth today and what it comes to at the end: `{payment, rate, years}`.
pub fn annuity_from_json(payload: &Value) -> Result<Value, String> {
    let request: AmountRequest = read(payload)?;
    let years = periods(&request.years, "years")?;
    let today = request.amount.times(&annuity(&request.rate, years)?);
    Ok(json!({
        "payment": as_sent(&request.amount),
        "rate": as_sent(&request.rate),
        "years": years,
        "present_value_annuity": text(&today, 2),
        "future_value_annuity": text(&today.times(&grown(&request.rate, years)?), 2),
    }))
}

/// What is paid back every year so that a loan is gone at the end: `{principal, rate, years}`.
///
/// It is what the sum gives, rounded once. The schedule of a real loan, whose last payment takes up the cents, is with the loans.
pub fn loan_repayment_from_json(payload: &Value) -> Result<Value, String> {
    let request: AmountRequest = read(payload)?;
    above_zero(&request.years, "years")?;
    let years = periods(&request.years, "years")?;
    let each = request.amount.over(&annuity(&request.rate, years)?);
    let paid = each.times(&request.years);
    Ok(json!({
        "principal": as_sent(&request.amount),
        "rate": as_sent(&request.rate),
        "years": years,
        "annual_repayment": text(&each, 2),
        "total_paid": text(&paid, 2),
        "total_interest": text(&paid.minus(&request.amount), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct FlowsRequest {
    cash_flows: Vec<Money>,
    rate: Money,
}

/// What each of several yearly flows is worth today, and all of them together: `{cash_flows, rate}`.
pub fn cash_flows_from_json(payload: &Value) -> Result<Value, String> {
    let request: FlowsRequest = read(payload)?;
    let today = all_today(&request.cash_flows, &request.rate)?;
    let mut rows = Vec::with_capacity(today.len());
    for (year, (flow, worth)) in (1..).zip(request.cash_flows.iter().zip(&today)) {
        rows.push(json!({
            "year": year,
            "cash_flow": as_sent(flow),
            "discount_factor": text(&factor(&request.rate, year)?, 6),
            "present_value": text(worth, 2),
        }));
    }
    Ok(json!({
        "rate": as_sent(&request.rate),
        "present_values": rows,
        "total_present_value": text(&Money::sum(&today), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct PerpetuityRequest {
    #[serde(alias = "initial_cash_flow")]
    annual_cash_flow: Money,
    #[serde(alias = "discount_rate")]
    rate: Money,
    #[serde(default)]
    growth_rate: Money,
}

/// What an amount every year without an end is worth today, when it stays the same or grows: `{annual_cash_flow, rate,
/// growth_rate}`. The first comes a year from now. The rate has to be above the growth, or there would be no end to the worth.
pub fn perpetuity_from_json(payload: &Value) -> Result<Value, String> {
    let request: PerpetuityRequest = read(payload)?;
    Ok(json!({
        "annual_cash_flow": as_sent(&request.annual_cash_flow),
        "rate": as_sent(&request.rate),
        "growth_rate": as_sent(&request.growth_rate),
        "present_value": text(&forever(&request.annual_cash_flow, &request.rate, &request.growth_rate)?, 2),
    }))
}

/// What a flow that comes in a year, and then grows by the same part every year, is worth today.
pub fn forever(next: &Money, rate: &Money, growing: &Money) -> Result<Money, String> {
    let apart = rate.minus(growing);
    if apart <= Money::zero() {
        return Err(format!(
            "the rate, {}, has to be above the growth, {}",
            rate.to_every_place(),
            growing.to_every_place()
        ));
    }
    Ok(next.over(&apart))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).unwrap()
    }

    #[test]
    fn an_amount_grows_and_comes_back() {
        let asked = |compounding: &str| json!({ "principal": 1000, "rate": 0.12, "years": 2, "compounding": compounding });
        let after = |compounding: &str| {
            future_value_from_json(&asked(compounding)).unwrap()["future_value"].clone()
        };
        assert_eq!(after("annually"), "1254.40");
        assert_eq!(after("quarterly"), "1266.77");
        assert_eq!(after("monthly"), "1269.73");
        assert!(future_value_from_json(&asked("weekly"))
            .unwrap_err()
            .contains("weekly"));
        let back = json!({ "future_value": "1254.40", "rate": 0.12, "years": 2 });
        let back = present_value_from_json(&back).unwrap();
        assert_eq!(back["present_value"], "1000.00");
        assert_eq!(back["discount_factor"], "0.797194");
    }

    #[test]
    fn a_long_amount_keeps_its_cents_over_the_years() {
        let asked = json!({ "principal": "100000000000000000000.01", "rate": 0.1, "years": 2 });
        let after = future_value_from_json(&asked).unwrap();
        assert_eq!(after["future_value"], "121000000000000000000.01");
        assert_eq!(after["interest_earned"], "21000000000000000000.00");
    }

    #[test]
    fn a_time_or_a_rate_that_cannot_be_counted_is_refused() {
        let with = |rate: &str, years: &str| {
            present_value_from_json(&json!({ "future_value": 1, "rate": rate, "years": years }))
        };
        assert!(with("0.1", "1200").is_ok());
        for (rate, years) in [("0.1", "1201"), ("0.1", "2.5"), ("0.1", "-1"), ("-1", "1")] {
            assert!(with(rate, years).is_err(), "{rate} {years}");
        }
        assert!(all_today(&vec![m("1"); 1201], &m("0.1")).is_err());
    }

    #[test]
    fn a_long_rate_over_a_hundred_years_of_months_ends() {
        let rate = m("0.1234567890123456789012345678901234");
        let paid = all_today(&vec![m("1"); 1200], &rate).unwrap();
        let once = annuity(&rate, 1200).unwrap();
        assert_eq!(Money::sum(&paid).round(25), once.round(25));
    }

    #[test]
    fn interest_without_interest_and_a_rate_for_a_whole_year() {
        let half =
            simple_interest_from_json(&json!({ "principal": 1000, "rate": 0.1, "years": 0.5 }))
                .unwrap();
        assert_eq!(half["total_amount"], "1050.00");
        let year =
            effective_rate_from_json(&json!({ "nominal_rate": 0.12, "compounding_per_year": 12 }))
                .unwrap();
        assert_eq!(year["effective_annual_rate"], "0.126825");
        assert_eq!(year["effective_rate_percent"], "12.68");
    }

    #[test]
    fn the_same_amount_every_year() {
        let asked = |rate: &str| json!({ "payment": 100, "rate": rate, "years": 3 });
        let paid = annuity_from_json(&asked("0.1")).unwrap();
        assert_eq!(paid["present_value_annuity"], "248.69");
        assert_eq!(paid["future_value_annuity"], "331.00");
        assert_eq!(
            annuity_from_json(&asked("0")).unwrap()["present_value_annuity"],
            "300.00"
        );
        let loan = |rate: &str| {
            loan_repayment_from_json(&json!({ "principal": 1000, "rate": rate, "years": 2 }))
                .unwrap()
        };
        assert_eq!(loan("0.1")["annual_repayment"], "576.19");
        assert_eq!(loan("0.1")["total_interest"], "152.38");
        assert_eq!(loan("0")["annual_repayment"], "500.00");
    }

    #[test]
    fn flows_that_differ_and_flows_without_an_end() {
        let flows =
            cash_flows_from_json(&json!({ "cash_flows": [110, 121], "rate": 0.1 })).unwrap();
        assert_eq!(flows["present_values"][1]["present_value"], "100.00");
        assert_eq!(flows["present_values"][1]["discount_factor"], "0.826446");
        assert_eq!(flows["total_present_value"], "200.00");
        let forever = |growth: &str| {
            perpetuity_from_json(
                &json!({ "annual_cash_flow": 100, "rate": 0.08, "growth_rate": growth }),
            )
        };
        assert_eq!(forever("0").unwrap()["present_value"], "1250.00");
        assert_eq!(forever("0.03").unwrap()["present_value"], "2000.00");
        assert!(forever("0.08").is_err());
    }
}

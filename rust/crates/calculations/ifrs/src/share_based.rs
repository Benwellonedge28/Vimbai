//! IFRS 2: what shares and share options given to staff cost, and when.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::dates::years_through;
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, not_below_zero, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;
use vimbai_market_risk::black_scholes::{self, Terms};
use vimbai_market_risk::growth;
use vimbai_treasury_fx::exotics;

fn whole(number: i64) -> Money {
    Money::from_i64(number)
}

fn smaller(one: Money, other: Money) -> Money {
    if one < other {
        one
    } else {
        other
    }
}

/// A number of options, written as a JSON number.
fn count(of: &Money) -> Result<Value, String> {
    let written = of.truncate().to_fixed(0);
    let number: i64 = written
        .parse()
        .map_err(|_| format!("{written} options are too many"))?;
    Ok(json!(number))
}

#[derive(Debug, Clone, Deserialize)]
struct VestingCondition {
    /// `service`, `performance` or `market`. The chance of a market condition is already in the fair value.
    condition_type: String,
    /// How likely it is to be met, from 0 to 1.
    probability_assessment: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Grant {
    option_id: String,
    grant_date: String,
    number_of_options: i64,
    exercise_price: Money,
    /// On the day it was given; for one that is paid in money, on the reporting date.
    fair_value_per_option: Money,
    vesting_period_years: i64,
    #[serde(default)]
    vesting_conditions: Vec<VestingCondition>,
    /// The part of the staff expected to leave before the end, from 0 to 1.
    #[serde(default)]
    expected_forfeiture: Money,
    /// What earlier reports charged for it. Without it, a year ago is worked out from the same expectations.
    #[serde(default)]
    expensed_before: Option<Money>,
}

struct Charged {
    answer: Value,
    so_far: Money,
    in_period: Money,
    /// The part of the vesting period that has passed.
    served: Money,
}

fn charge(grant: &Grant, reporting_date: &str) -> Result<Charged, String> {
    let named = |problem: String| format!("grant {}: {problem}", grant.option_id);
    let granted = whole(grant.number_of_options);
    not_below_zero(&granted, "number_of_options").map_err(named)?;
    not_below_zero(&grant.fair_value_per_option, "fair_value_per_option").map_err(named)?;
    not_below_zero(&grant.exercise_price, "exercise_price").map_err(named)?;
    if grant.vesting_period_years <= 0 {
        return Err(named("vesting_period_years must be above zero".to_string()));
    }
    let one = whole(1);
    from_zero_to(&grant.expected_forfeiture, 1, "expected_forfeiture").map_err(named)?;
    let mut chance = one.minus(&grant.expected_forfeiture);
    for condition in &grant.vesting_conditions {
        let probability = &condition.probability_assessment;
        from_zero_to(probability, 1, "probability_assessment").map_err(named)?;
        match condition.condition_type.as_str() {
            "market" => {}
            "service" | "performance" => chance = chance.times(probability),
            other => {
                let words = "use service, performance or market";
                return Err(named(format!("condition_type {other:?}: {words}")));
            }
        }
    }
    let expected = granted.times(&chance).truncate();
    let years = years_through(&grant.grant_date, reporting_date).ok_or_else(|| {
        named("grant_date and reporting_date are needed, as year-month-day".to_string())
    })?;
    let vesting = whole(grant.vesting_period_years);
    let total = expected.times(&grant.fair_value_per_option);
    let after = |years: Money| total.times(&smaller(years, vesting.clone())).over(&vesting);
    let so_far = after(years.clone()).round(2);
    let before = match &grant.expensed_before {
        Some(before) => before.clone(),
        None => after(years.minus(&one).max_zero()).round(2),
    };
    let in_period = so_far.minus(&before);
    Ok(Charged {
        answer: json!({
            "option_id": grant.option_id,
            "grant_date": grant.grant_date,
            "options_granted": grant.number_of_options,
            "options_expected_to_vest": count(&expected).map_err(named)?,
            "forfeiture_rate": text(&one.minus(&chance), 4),
            "cumulative_expense": text(&so_far, 2),
            "period_expense": text(&in_period, 2),
        }),
        so_far,
        in_period,
        served: smaller(years, vesting.clone()).over(&vesting),
    })
}

/// The charge of the year and so far for each grant, what is owed for those paid in money, and the shares that would be
/// added for nothing.
///
/// Until 2026-12-26 the charge so far was always two years, one in twenty was always taken to leave, half of what is paid
/// in money was always earned, and options paid in money counted as new shares.
pub fn grants_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        #[serde(default)]
        company_id: String,
        reporting_date: String,
        #[serde(default)]
        equity_settled_grants: Vec<Grant>,
        #[serde(default)]
        cash_settled_grants: Vec<Grant>,
        #[serde(default)]
        shares_issued: i64,
        share_price_at_reporting: Money,
        /// Over the year. Without it, the price at the end is used.
        #[serde(default)]
        average_share_price: Option<Money>,
    }
    let request: Request = read(payload)?;
    let all = |grants: &[Grant]| -> Result<Vec<Charged>, String> {
        let date = &request.reporting_date;
        grants.iter().map(|grant| charge(grant, date)).collect()
    };
    let equity = all(&request.equity_settled_grants)?;
    let cash = all(&request.cash_settled_grants)?;
    let in_period = |charged: &[Charged]| Money::sum(charged.iter().map(|one| &one.in_period));
    let so_far = |charged: &[Charged]| Money::sum(charged.iter().map(|one| &one.so_far));
    let answers = |charged: Vec<Charged>| -> Vec<Value> {
        charged.into_iter().map(|one| one.answer).collect()
    };

    let price = request
        .average_share_price
        .as_ref()
        .unwrap_or(&request.share_price_at_reporting);
    not_below_zero(price, "the share price")?;
    let mut added = Money::zero();
    for (grant, charged) in request.equity_settled_grants.iter().zip(&equity) {
        // the work still to be done is a part of what the staff pay
        let to_serve = whole(1).minus(&charged.served);
        let pays = grant.fair_value_per_option.times(&to_serve);
        let pays = pays.plus(&grant.exercise_price);
        if pays < *price {
            let options = whole(grant.number_of_options);
            added = added.plus(&options.times(&price.minus(&pays)).over(price));
        }
    }
    let shares = whole(request.shares_issued);
    let (equity_charge, cash_charge) = (in_period(&equity), in_period(&cash));
    Ok(json!({
        "company_id": request.company_id,
        "reporting_date": request.reporting_date,
        "equity_settled_expense": text(&equity_charge, 2),
        "cash_settled_expense": text(&cash_charge, 2),
        "total_expense": text(&equity_charge.plus(&cash_charge), 2),
        "liability_for_cash_settled": text(&so_far(&cash), 2),
        "equity_reserve": text(&so_far(&equity), 2),
        "dilutive_effect": count(&added)?,
        "dilutive_percentage": text_or_null(percent(&added.truncate(), &shares).as_ref(), 2),
        "equity_settled_vesting": answers(equity),
        "cash_settled_vesting": answers(cash),
    }))
}

/// What an option to buy one share is worth today, by Black and Scholes with a steady dividend.
///
/// `call` is the usual one. `lookback` takes the best price of its life and `barrier` starts or stops at a price; both are
/// priced only for a share without a dividend. For options staff use early, `time_to_expiry` is the life that is expected.
///
/// Until 2026-12-26 the exercise price was not in the value at all.
pub fn fair_value_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        option_type: String,
        spot_price: Money,
        exercise_price: Money,
        time_to_expiry: Money,
        risk_free_rate: Money,
        volatility: Money,
        #[serde(default)]
        dividend_yield: Money,
    }
    let request: Request = read(payload)?;
    for (name, figure) in [
        ("spot_price", &request.spot_price),
        ("exercise_price", &request.exercise_price),
        ("time_to_expiry", &request.time_to_expiry),
        ("volatility", &request.volatility),
    ] {
        above_zero(figure, name)?;
    }
    not_below_zero(&request.dividend_yield, "dividend_yield")?;
    let places = black_scholes::PLACES;
    let lost = request.dividend_yield.times(&request.time_to_expiry);
    let spot = request
        .spot_price
        .times(&growth::e_to(&lost.negate(), places)?);
    let terms = Terms {
        to_buy: true,
        spot,
        strike: request.exercise_price.clone(),
        years: request.time_to_expiry.clone(),
        rate: request.risk_free_rate.clone(),
        volatility: request.volatility.clone(),
    };
    let usual = black_scholes::value(&terms)?.premium;
    let value = match request.option_type.as_str() {
        "call" | "european" | "vanilla" => usual.clone(),
        "lookback" | "barrier" if !lost.is_zero() => {
            return Err(format!(
                "dividend_yield: a {} option is priced only without a dividend",
                request.option_type
            ))
        }
        "lookback" | "barrier" => {
            let mut asked = payload.clone();
            asked["strike_price"] = json!(request.exercise_price);
            asked["is_call"] = json!(true);
            let priced = exotics::price_derivative(&read(&asked)?)?;
            read(&priced["estimated_price"])?
        }
        other => {
            let words = "use call, lookback or barrier";
            return Err(format!("option_type {other:?}: {words}"));
        }
    };
    let root = terms.years.square_root().ok_or("time_to_expiry")?;
    let spread = terms.volatility.times(&root);
    let drift = terms.volatility.pow(2).over(&whole(2)).plus(&terms.rate);
    let log = growth::logarithm(&terms.spot.over(&terms.strike), places)?;
    let d1 = log.plus(&drift.times(&terms.years)).over(&spread);
    Ok(json!({
        "option_type": request.option_type,
        "spot_price": as_sent(&request.spot_price),
        "exercise_price": as_sent(&request.exercise_price),
        "time_to_expiry": request.time_to_expiry,
        "risk_free_rate": request.risk_free_rate,
        "volatility": request.volatility,
        "dividend_yield": request.dividend_yield,
        "d1": text(&d1, 4),
        "d2": text(&d1.minus(&spread), 4),
        "calculated_fair_value": text(&value, 4),
        // how many times the usual option it is worth
        "adjustment_applied": text_or_null(ratio(&value, &usual).as_ref(), 4),
    }))
}

/// How likely a target is to be reached, and what part of the charge is made for it.
///
/// A chance that was sent is taken as it is. Without one, the figure so far is carried on in a straight line to the end of
/// `measurement_period` when `years_elapsed` was sent, and compared as it stands otherwise.
///
/// Until 2026-12-26 every period was taken to last three years, and a target on the share price lowered the charge.
pub fn condition_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        condition_type: String,
        target_metric: Money,
        current_metric: Money,
        measurement_period: Money,
        #[serde(default)]
        years_elapsed: Option<Money>,
        #[serde(default)]
        probability_based_on_regression: Option<Money>,
    }
    let request: Request = read(payload)?;
    above_zero(&request.target_metric, "target_metric")?;
    above_zero(&request.measurement_period, "measurement_period")?;
    let achieved = request.current_metric.over(&request.target_metric);
    // the total return on the share is a market condition
    let market = request.condition_type == "TSR";
    let (chance, basis) = match (
        &request.probability_based_on_regression,
        &request.years_elapsed,
    ) {
        (Some(chance), _) => {
            from_zero_to(chance, 1, "probability_based_on_regression")?;
            (Some(chance.clone()), "sent")
        }
        (None, _) if market => (None, "not sent"),
        (None, Some(elapsed)) => {
            above_zero(elapsed, "years_elapsed")?;
            let whole_time = &request.measurement_period;
            let part = smaller(elapsed.clone(), whole_time.clone());
            let projected = achieved.times(whole_time).over(&part);
            (Some(projected), "straight line to the end of the period")
        }
        (None, None) => (Some(achieved.clone()), "reached so far"),
    };
    let chance = chance.map(|chance| smaller(chance, whole(1)).max_zero());
    // the fair value already has the chance of a market condition, so the whole charge is made
    let multiplier = if market {
        Some(whole(1))
    } else {
        chance.clone()
    };
    Ok(json!({
        "condition_type": request.condition_type,
        "target_metric": request.target_metric,
        "current_metric": request.current_metric,
        "achievement_rate": text(&achieved, 4),
        "measurement_period": request.measurement_period,
        "expected_achievement_probability": text_or_null(chance.as_ref(), 4),
        "expense_multiplier": text_or_null(multiplier.as_ref(), 4),
        "basis": basis,
    }))
}

/// What changing a grant costs. The fair values are for one option, on the day of the change; `cumulative_expense_original`
/// is what the whole grant was charged so far.
///
/// - A change never lowers the charge: a lower value, or a longer time, leaves the first grant as it was.
/// - More value for each option, and further options, are charged over the time that is left.
/// - Options that are taken away are charged at once, for what was not charged yet.
///
/// Until 2026-12-26 the number of options was not used, so the change of a grant cost what one option cost.
pub fn modification_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        original_grant_date: String,
        original_fair_value: Money,
        original_options: i64,
        modification_date: String,
        new_fair_value: Money,
        new_options: i64,
        new_vesting_period: i64,
        /// Needed when the new period is the longer one.
        #[serde(default)]
        original_vesting_period: Option<i64>,
        years_elapsed: i64,
        cumulative_expense_original: Money,
    }
    let request: Request = read(payload)?;
    for (name, figure) in [
        ("original_options", request.original_options),
        ("new_options", request.new_options),
        ("years_elapsed", request.years_elapsed),
    ] {
        not_below_zero(&whole(figure), name)?;
    }
    above_zero(&whole(request.new_vesting_period), "new_vesting_period")?;
    let (was, now) = (&request.original_fair_value, &request.new_fair_value);
    not_below_zero(was, "original_fair_value")?;
    not_below_zero(now, "new_fair_value")?;
    let period = match request.original_vesting_period {
        Some(first) if first <= 0 => {
            return Err("original_vesting_period must be above zero".to_string())
        }
        Some(first) => first.min(request.new_vesting_period),
        None => request.new_vesting_period,
    };
    let kept = request.original_options.min(request.new_options);
    let taken = whole(request.original_options - kept);
    let further = whole(request.new_options - kept);
    let kept = whole(kept);

    let more_each = now.minus(was).max_zero();
    let incremental = more_each.times(&kept).plus(&further.times(now));
    let charged = &request.cumulative_expense_original;
    let original = whole(request.original_options);
    let charged_for = |options: &Money| ratio(options, &original).unwrap_or_default();
    let charged_for_kept = charged.times(&charged_for(&kept));
    let accelerated = taken.times(was).minus(&charged.minus(&charged_for_kept));

    let elapsed = whole(request.years_elapsed.min(period));
    let earned = kept.times(was).times(&elapsed).over(&whole(period));
    let behind = earned.minus(&charged_for_kept).max_zero();
    let left = (period - request.years_elapsed).max(0);
    let left_for_new = (request.new_vesting_period - request.years_elapsed).max(0);
    // what is left of the time carries the rest, and without any time left it is charged now
    let (yearly, now_too) = if left_for_new > 0 {
        (incremental.over(&whole(left_for_new)), Money::zero())
    } else {
        (Money::zero(), incremental.clone())
    };
    let first_yearly = if left > 0 {
        let rest = kept.times(was).minus(&charged_for_kept).minus(&behind);
        rest.over(&whole(left)).max_zero()
    } else {
        Money::zero()
    };
    let at_once = behind.plus(&accelerated.max_zero()).plus(&now_too).round(2);
    let yearly = yearly.round(2);
    Ok(json!({
        "original_grant_date": request.original_grant_date,
        "modification_date": request.modification_date,
        "original_fair_value": as_sent(was),
        "new_fair_value": as_sent(now),
        "incremental_fair_value": as_sent(&more_each),
        "incremental_expense": text(&incremental, 2),
        "original_options": request.original_options,
        "new_options": request.new_options,
        "years_elapsed": request.years_elapsed,
        "remaining_vesting_period": left_for_new,
        "catch_up_expense": text(&at_once, 2),
        "prospective_expense": text(&yearly, 2),
        "original_yearly_expense": text(&first_yearly, 2),
        "total_modification_impact": text(&at_once.plus(&yearly), 2),
    }))
}

/// Shares of the parent given to the staff of a company it owns.
///
/// What is paid in money is a cost of that company, so its other owners carry their part; `nci_percentage` says how much of
/// it is theirs. Until 2026-12-26 they always carried a tenth of their own share of the company.
pub fn group_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        parent_equity_settled: Money,
        parent_cash_settled: Money,
        non_controlling_interests: Money,
        #[serde(default)]
        nci_percentage: Option<Money>,
        transaction_type: String,
    }
    let request: Request = read(payload)?;
    if let Some(theirs) = &request.nci_percentage {
        from_zero_to(theirs, 100, "nci_percentage")?;
    }
    let (treatment, impact, theirs) = match request.transaction_type.as_str() {
        "equity_for_equity" => (
            "equity-settled - no change in accounting",
            "equity reserve",
            Some(Money::zero()),
        ),
        "cash_for_equity" | "cash_for_cash" => (
            "cash-settled - remeasurement required",
            "liability",
            request.nci_percentage.as_ref().map(|theirs| {
                let part = request.parent_cash_settled.times(theirs);
                part.over(&whole(100))
            }),
        ),
        other => {
            let words = "use equity_for_equity, cash_for_equity or cash_for_cash";
            return Err(format!("transaction_type {other:?}: {words}"));
        }
    };
    Ok(json!({
        "transaction_type": request.transaction_type,
        "parent_equity_settled": as_sent(&request.parent_equity_settled),
        "parent_cash_settled": as_sent(&request.parent_cash_settled),
        "non_controlling_interests": as_sent(&request.non_controlling_interests),
        "nci_impact": text_or_null(theirs.as_ref(), 2),
        "treatment": treatment,
        "financial_statement_impact": impact,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant() -> Value {
        json!({"option_id": "E1", "grant_date": "2024-01-01", "number_of_options": 10000,
               "exercise_price": "5.00", "fair_value_per_option": "2.00", "vesting_period_years": 4,
               "vesting_conditions": [
                   {"condition_type": "service", "probability_assessment": "0.9"},
                   {"condition_type": "market", "probability_assessment": "0.1"}]})
    }

    fn report(equity: Vec<Value>, cash: Vec<Value>) -> Result<Value, String> {
        grants_from_json(&json!({
            "company_id": "c-1", "reporting_date": "2026-12-31", "equity_settled_grants": equity,
            "cash_settled_grants": cash, "share_price_at_reporting": "10.00", "shares_issued": 100000}))
    }

    #[test]
    fn a_grant_is_charged_over_the_years_it_is_earned() {
        let out = report(vec![grant()], vec![]).unwrap();
        // 9000 of 2 over four years, three of them gone
        let row = &out["equity_settled_vesting"][0];
        assert_eq!(row["options_expected_to_vest"], 9000);
        assert_eq!(row["forfeiture_rate"], "0.1000");
        assert_eq!(row["cumulative_expense"], "13500.00");
        assert_eq!(row["period_expense"], "4500.00");
        assert_eq!(out["equity_reserve"], "13500.00");
        assert_eq!(out["total_expense"], "4500.00");
    }

    #[test]
    fn staff_who_leave_and_a_charge_already_made_are_taken_from_the_request() {
        let mut one = grant();
        one["expected_forfeiture"] = json!("0.05");
        one["expensed_before"] = json!("9500");
        let out = report(vec![one], vec![]).unwrap();
        let row = &out["equity_settled_vesting"][0];
        assert_eq!(row["options_expected_to_vest"], 8550);
        assert_eq!(row["cumulative_expense"], "12825.00");
        assert_eq!(row["period_expense"], "3325.00");
    }

    #[test]
    fn a_grant_that_is_earned_is_not_charged_again() {
        let mut one = grant();
        one["vesting_period_years"] = json!(2);
        let out = report(vec![one], vec![]).unwrap();
        assert_eq!(out["equity_reserve"], "18000.00");
        assert_eq!(out["equity_settled_expense"], "0.00");
    }

    #[test]
    fn what_is_paid_in_money_is_owed_as_it_is_earned() {
        let out = report(vec![], vec![grant()]).unwrap();
        assert_eq!(out["liability_for_cash_settled"], "13500.00");
        assert_eq!(out["cash_settled_expense"], "4500.00");
        assert_eq!(out["equity_reserve"], "0.00");
        assert_eq!(out["dilutive_effect"], 0);
    }

    #[test]
    fn only_options_worth_using_add_shares() {
        let mut dear = grant();
        dear["exercise_price"] = json!("12");
        let out = report(vec![grant(), dear], vec![grant()]).unwrap();
        // 5 and a quarter of 2 is paid for a share of 10
        assert_eq!(out["dilutive_effect"], 4500);
        assert_eq!(out["dilutive_percentage"], "4.50");
    }

    #[test]
    fn a_grant_that_cannot_be_right_is_refused_by_name() {
        for (field, value) in [
            ("vesting_period_years", json!(0)),
            ("grant_date", json!("")),
            ("number_of_options", json!(-1)),
            ("expected_forfeiture", json!("1.5")),
            ("fair_value_per_option", json!("two")),
        ] {
            let mut one = grant();
            one[field] = value;
            assert!(report(vec![one], vec![]).is_err(), "{field}");
        }
        let mut one = grant();
        one["vesting_period_years"] = json!(0);
        let error = report(vec![one], vec![]).unwrap_err();
        assert!(error.contains("grant E1"), "{error}");
    }

    #[test]
    fn a_large_grant_keeps_every_cent() {
        let mut one = grant();
        one["number_of_options"] = json!(2);
        one["vesting_conditions"] = json!([]);
        one["vesting_period_years"] = json!(1);
        one["fair_value_per_option"] = json!("123456789012345678901.55");
        let out = report(vec![one], vec![]).unwrap();
        assert_eq!(out["equity_reserve"], "246913578024691357803.10");
    }

    fn option(option_type: &str, strike: &str, dividend: &str) -> Value {
        json!({"option_type": option_type, "spot_price": "100", "exercise_price": strike,
               "time_to_expiry": "1", "risk_free_rate": "0.05", "volatility": "0.2",
               "dividend_yield": dividend})
    }

    #[test]
    fn the_price_the_staff_pay_is_in_the_value() {
        let out = fair_value_from_json(&option("call", "100", "0")).unwrap();
        assert_eq!(out["calculated_fair_value"], "10.4506");
        assert_eq!(out["d1"], "0.3500");
        assert_eq!(out["d2"], "0.1500");
        assert_eq!(out["adjustment_applied"], "1.0000");
        let dear = fair_value_from_json(&option("call", "120", "0")).unwrap();
        assert_eq!(dear["calculated_fair_value"], "3.2475");
    }

    #[test]
    fn a_dividend_lowers_the_value() {
        let out = fair_value_from_json(&option("call", "100", "0.03")).unwrap();
        assert_eq!(out["calculated_fair_value"], "8.6525");
    }

    #[test]
    fn a_special_option_has_its_own_price() {
        let best = fair_value_from_json(&option("lookback", "105", "0")).unwrap();
        let usual = fair_value_from_json(&option("call", "105", "0")).unwrap();
        let read = |out: &Value| Money::parse(out["calculated_fair_value"].as_str().unwrap());
        assert!(read(&best).unwrap() > read(&usual).unwrap());
        let mut stops = option("barrier", "100", "0");
        assert!(fair_value_from_json(&stops).is_err());
        stops["barrier_price"] = json!("90");
        stops["barrier_type"] = json!("knock_out");
        let stops = fair_value_from_json(&stops).unwrap();
        assert!(read(&stops).unwrap() < Money::parse("10.4506").unwrap());
        assert!(fair_value_from_json(&option("lookback", "105", "0.01")).is_err());
        assert!(fair_value_from_json(&option("put", "105", "0")).is_err());
    }

    fn condition(kind: &str) -> Value {
        json!({"condition_type": kind, "target_metric": "100", "current_metric": "60",
               "measurement_period": "4"})
    }

    #[test]
    fn a_target_is_followed_to_the_end_of_its_own_period() {
        let out = condition_from_json(&condition("EPS_growth")).unwrap();
        assert_eq!(out["expected_achievement_probability"], "0.6000");
        assert_eq!(out["basis"], "reached so far");
        let mut asked = condition("EPS_growth");
        asked["years_elapsed"] = json!("3");
        let out = condition_from_json(&asked).unwrap();
        assert_eq!(out["expected_achievement_probability"], "0.8000");
        asked["probability_based_on_regression"] = json!("0.42");
        let out = condition_from_json(&asked).unwrap();
        assert_eq!(out["expense_multiplier"], "0.4200");
    }

    #[test]
    fn a_target_on_the_share_price_does_not_lower_the_charge() {
        let out = condition_from_json(&condition("TSR")).unwrap();
        assert_eq!(out["expected_achievement_probability"], Value::Null);
        assert_eq!(out["expense_multiplier"], "1.0000");
        let mut asked = condition("TSR");
        asked["target_metric"] = json!("0");
        assert!(condition_from_json(&asked).is_err());
    }

    fn change(new_value: &str, new_options: i64, new_period: i64) -> Value {
        json!({"original_grant_date": "2024-01-01", "original_fair_value": "5", "original_options": 1000,
               "modification_date": "2026-01-01", "new_fair_value": new_value,
               "new_options": new_options, "new_vesting_period": new_period,
               "original_vesting_period": 4, "years_elapsed": 2,
               "cumulative_expense_original": "2500"})
    }

    #[test]
    fn more_value_and_more_options_are_charged_over_the_time_left() {
        let out = modification_from_json(&change("6", 1200, 4)).unwrap();
        // 1000 times 1, and 200 times 6
        assert_eq!(out["incremental_expense"], "2200.00");
        assert_eq!(out["prospective_expense"], "1100.00");
        assert_eq!(out["original_yearly_expense"], "1250.00");
        assert_eq!(out["catch_up_expense"], "0.00");
    }

    #[test]
    fn a_change_never_lowers_the_charge() {
        let out = modification_from_json(&change("3", 1000, 6)).unwrap();
        assert_eq!(out["incremental_expense"], "0.00");
        assert_eq!(out["original_yearly_expense"], "1250.00");
        assert_eq!(out["total_modification_impact"], "0.00");
    }

    #[test]
    fn a_shorter_time_and_options_taken_away_are_charged_at_once() {
        let out = modification_from_json(&change("5", 1000, 2)).unwrap();
        assert_eq!(out["catch_up_expense"], "2500.00");
        assert_eq!(out["remaining_vesting_period"], 0);
        let out = modification_from_json(&change("5", 600, 4)).unwrap();
        // 400 times 5, of which half was charged
        assert_eq!(out["catch_up_expense"], "1000.00");
        assert_eq!(out["original_yearly_expense"], "750.00");
    }

    #[test]
    fn the_other_owners_carry_their_own_part() {
        let asked = |kind: &str, theirs: Value| {
            group_from_json(
                &json!({"parent_equity_settled": "0", "parent_cash_settled": "100000",
                "non_controlling_interests": "50000", "transaction_type": kind,
                "nci_percentage": theirs}),
            )
        };
        let out = asked("cash_for_equity", json!("25")).unwrap();
        assert_eq!(out["nci_impact"], "25000.00");
        assert_eq!(out["financial_statement_impact"], "liability");
        let out = asked("cash_for_equity", Value::Null).unwrap();
        assert_eq!(out["nci_impact"], Value::Null);
        let out = asked("equity_for_equity", Value::Null).unwrap();
        assert_eq!(out["nci_impact"], "0.00");
        assert!(asked("swap", Value::Null).is_err());
    }
}

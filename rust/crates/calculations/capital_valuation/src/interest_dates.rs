//! Interest between two days, counted the way the contract says.
//!
//! The contract names how its days are counted. It is never guessed: 90 days are 90 of 360 for one bank and 90 of 365 for another.

use std::num::NonZeroU16;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_calendar::arithmetic::MonthEnd;
use vimbai_calendar::conventions::business_day::Convention;
use vimbai_calendar::conventions::day_count::{DayCount, YearFraction};
use vimbai_calendar::schedules::{CountedFrom, OddPeriod, ScheduleDefinition};
use vimbai_common::figures::{as_sent, read, text};
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct InterestRequest {
    principal: Money,
    /// 8 for eight percent a year.
    rate_percent: Money,
    from: String,
    to: String,
    day_count: String,
    /// How often interest is paid. Without it, once, at the end.
    pays_every_months: Option<u8>,
    /// Whether whole periods are counted from the `start` or the `end`.
    #[serde(default)]
    counted_from: String,
    /// Whether days left over are a `short` period or make the one beside them `long`.
    #[serde(default)]
    odd_period: String,
    /// How many places money has: 2 when it is not said, and 0 for yen.
    places: Option<i64>,
}

const WAYS: &str = "actual/360, actual/365, actual/365L, actual/actual ISDA, actual/actual ICMA, actual/actual AFB, 30/360, 30/360 US, 30E/360, 30E/360 ISDA, 30E+/360 or NL/365";

fn day(text: &str, name: &str) -> Result<CivilDate, String> {
    read_date(text.trim()).map_err(|_| format!("write {name} like 2027-01-31"))
}

fn way(named: &str, to: CivilDate, months: Option<u8>) -> Result<DayCount, String> {
    let often = |what: &str| months.ok_or_else(|| format!("{what} needs pays_every_months"));
    Ok(match named.trim().to_lowercase().as_str() {
        "actual/360" => DayCount::Actual360,
        "actual/365" => DayCount::Actual365Fixed,
        "actual/365l" => DayCount::Actual365L {
            paid_yearly: often("actual/365L")? == 12,
        },
        "actual/actual isda" => DayCount::ActualActualIsda,
        // the periods are counted from one of the two ends, which is set below
        "actual/actual icma" => DayCount::ActualActualIcma {
            pays_on: to,
            months: often("actual/actual ICMA")?,
        },
        "actual/actual afb" => DayCount::ActualActualAfb,
        "30/360" => DayCount::Thirty360Bond,
        "30/360 us" => DayCount::Thirty360Us,
        "30e/360" => DayCount::ThirtyE360,
        "30e/360 isda" => DayCount::ThirtyE360Isda { contract_ends: to },
        "30e+/360" => DayCount::ThirtyEPlus360,
        "nl/365" => DayCount::NoLeap365,
        _ => return Err(format!("day_count has to be {WAYS}")),
    })
}

/// Interest for each period and in all. Each period is rounded, because each is paid, and the total is what is paid.
pub fn interest_between_dates_from_json(payload: &Value) -> Result<Value, String> {
    let asked: InterestRequest = read(payload)?;
    let (from, to) = (day(&asked.from, "from")?, day(&asked.to, "to")?);
    if to <= from {
        return Err("to has to be after from".to_string());
    }
    let places = asked.places.unwrap_or(2);
    if !(0..=6).contains(&places) {
        return Err("places has to be from 0 to 6".to_string());
    }
    let counted_from = match asked.counted_from.as_str() {
        "" | "start" => CountedFrom::Start,
        "end" => CountedFrom::End,
        _ => return Err("counted_from has to be start or end".to_string()),
    };
    let odd_period = match asked.odd_period.as_str() {
        "" | "short" => OddPeriod::Short,
        "long" => OddPeriod::Long,
        _ => return Err("odd_period has to be short or long".to_string()),
    };
    let mut count = way(&asked.day_count, to, asked.pays_every_months)?;
    if let DayCount::ActualActualIcma { pays_on, .. } = &mut count {
        if counted_from == CountedFrom::Start {
            *pays_on = from;
        }
    }

    let ends = match asked.pays_every_months {
        None => vec![(from, to)],
        Some(months) => {
            let months = NonZeroU16::new(u16::from(months))
                .ok_or_else(|| "pays_every_months has to be above 0".to_string())?;
            let contract = ScheduleDefinition {
                first_day: from,
                last_day: to,
                months,
                month_end: MonthEnd::Keep,
                counted_from,
                odd_period,
                convention: Convention::Unadjusted,
                pays_after: 0,
                fixes_before: None,
                calendar: None,
            };
            let periods = contract.periods().map_err(|error| error.to_string())?;
            periods.iter().map(|one| (one.starts, one.ends)).collect()
        }
    };

    let mut total = Money::zero();
    let mut rows = Vec::with_capacity(ends.len());
    for (starts, ends) in ends {
        let part = count
            .fraction(starts, ends)
            .map_err(|error| error.to_string())?;
        let interest = interest(&asked.principal, &asked.rate_percent, part).round(places);
        total = total.plus(&interest);
        rows.push(json!({
            "from": starts.to_string(),
            "to": ends.to_string(),
            "days": starts.days_until(ends),
            "part_of_year": format!("{}/{}", part.numerator(), part.denominator()),
            "interest": text(&interest, places),
        }));
    }
    Ok(json!({
        "principal": as_sent(&asked.principal),
        "rate_percent": as_sent(&asked.rate_percent),
        "day_count": asked.day_count.trim(),
        "periods": rows,
        "interest": text(&total, places),
    }))
}

/// Multiplied first and divided once.
fn interest(principal: &Money, rate_percent: &Money, part: YearFraction) -> Money {
    principal
        .times(rate_percent)
        .times(&Money::from_i64(part.numerator()))
        .over(&Money::from_i64(part.denominator()).times(&Money::from_i64(100)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(day_count: &str, from: &str, to: &str) -> Value {
        json!({"principal": "10000", "rate_percent": "5", "from": from, "to": to, "day_count": day_count})
    }

    #[test]
    fn ninety_days_are_not_the_same_for_every_bank() {
        for (way, interest) in [
            ("actual/360", "125.00"),
            ("Actual/365", "123.29"),
            ("30/360", "125.00"),
            ("actual/actual ISDA", "123.29"),
        ] {
            let answer = interest_between_dates_from_json(&asked(way, "2026-01-01", "2026-04-01"));
            assert_eq!(
                answer.expect("an answer")["interest"],
                json!(interest),
                "{way}"
            );
        }
    }

    #[test]
    fn a_bond_pays_the_same_every_half_year() {
        let mut bond = asked("actual/actual ICMA", "2026-08-31", "2028-02-29");
        assert!(interest_between_dates_from_json(&bond).is_err());
        bond["pays_every_months"] = json!(6);
        let answer = interest_between_dates_from_json(&bond).expect("an answer");
        let rows = answer["periods"].as_array().expect("rows");
        let shown: Vec<_> = rows
            .iter()
            .map(|row| (&row["to"], &row["interest"]))
            .collect();
        let half = json!("250.00");
        assert_eq!(
            shown,
            [
                (&json!("2027-02-28"), &half),
                (&json!("2027-08-31"), &half),
                (&json!("2028-02-29"), &half)
            ]
        );
        assert_eq!(answer["interest"], json!("750.00"));
    }

    #[test]
    fn days_left_over_are_paid_as_the_contract_says() {
        let mut loan = asked("30/360", "2027-01-15", "2027-07-01");
        loan["pays_every_months"] = json!(2);
        let count = |loan: &Value| {
            let answer = interest_between_dates_from_json(loan).expect("an answer");
            answer["periods"].as_array().map(Vec::len)
        };
        assert_eq!(count(&loan), Some(3));
        loan["odd_period"] = json!("long");
        assert_eq!(count(&loan), Some(2));
    }

    #[test]
    fn every_digit_of_a_large_amount_is_kept() {
        let mut large = asked("actual/360", "2026-01-01", "2026-04-01");
        large["principal"] = json!("123456789012345678901234567890.00");
        let answer = interest_between_dates_from_json(&large).expect("an answer");
        // half a cent goes to the even one, as everywhere in Vimbai
        assert_eq!(answer["interest"], json!("1543209862654320986265432098.62"));
        large["places"] = json!(0);
        let answer = interest_between_dates_from_json(&large).expect("an answer");
        assert_eq!(answer["interest"], json!("1543209862654320986265432099"));
    }

    #[test]
    fn what_is_not_said_is_asked_for() {
        let refused = |change: &str, value: Value| {
            let mut one = asked("actual/360", "2026-01-01", "2026-04-01");
            one[change] = value;
            interest_between_dates_from_json(&one).expect_err("refused")
        };
        assert!(refused("day_count", json!("")).contains("actual/360, actual/365"));
        assert!(refused("day_count", json!("actual/365L")).contains("pays_every_months"));
        assert!(refused("to", json!("2026-02-30")).contains("write to like"));
        assert!(refused("to", json!("2026-01-01")).contains("after from"));
        assert!(refused("pays_every_months", json!(0)).contains("above 0"));
        assert!(refused("places", json!(9)).contains("places"));
        assert!(refused("odd_period", json!("none")).contains("short or long"));
        let mut missing = asked("actual/360", "2026-01-01", "2026-04-01");
        missing.as_object_mut().expect("fields").remove("day_count");
        assert!(interest_between_dates_from_json(&missing).is_err());
    }
}

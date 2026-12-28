#![forbid(unsafe_code)]
//! The dates of a household: a day, a moment, and when a bill comes back.

use std::num::NonZeroU16;

use vimbai_calendar::arithmetic::{plus_months, MonthEnd};
use vimbai_calendar::business_days::WorkingWeek;
use vimbai_calendar::civil::Weekday;
use vimbai_calendar::recurrence::{Ends, Every, Recurrence};
use vimbai_common::dates::{day_of, day_part};
use vimbai_common::temporal::read_date;

fn number(part: &str) -> Option<i64> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

/// A `YYYY-MM-DD` date as a day number. A day that does not exist, such as 30 February, is no date.
pub fn parse_date(text: &str) -> Option<i64> {
    day_of(text)
}

/// A `YYYY-MM-DD` date, or a full timestamp, as seconds since the epoch. The time of day is kept so that interest
/// between two payments is counted in fractions of a day rather than whole ones.
pub fn parse_moment(text: &str) -> Option<i64> {
    let days = parse_date(text)?;
    let mut seconds = days * 86_400;
    let mut parts = text.split(['T', ' ']);
    parts.next();
    if let Some(time) = parts.next() {
        let mut hands = time.split(':');
        let hour = number(
            hands
                .next()
                .unwrap_or("0")
                .split(['+', 'Z'])
                .next()
                .unwrap_or("0"),
        )
        .unwrap_or(0);
        let minute = number(hands.next().unwrap_or("0")).unwrap_or(0);
        let second =
            number(hands.next().unwrap_or("0").split('.').next().unwrap_or("0")).unwrap_or(0);
        seconds += hour * 3600 + minute * 60 + second;
    }
    Some(seconds)
}

/// When an item is due after `due`. `since` is the day it was first due.
///
/// It is counted from `since`, so rent of the 31st is due on 28 February and on 31 March again. Until 2026-12-27 it stayed on the 28th.
pub fn next_due(since: &str, due: &str, frequency: &str) -> Option<String> {
    let due = read_date(day_part(due)).ok()?;
    let since = read_date(day_part(since))
        .ok()
        .filter(|since| *since <= due)
        .unwrap_or(due);
    let months = |number| Some(Every::Months(NonZeroU16::new(number)?, MonthEnd::Last));
    let every = match frequency {
        "weekly" => {
            let on = WorkingWeek::new(&[Weekday::of(since)]).ok()?;
            Every::Weeks(NonZeroU16::MIN, on)
        }
        "monthly" => months(1)?,
        "quarterly" => months(3)?,
        "yearly" => months(12)?,
        _ => return None,
    };
    let bill = Recurrence::new(since, every, Ends::Never).ok()?;
    Some(bill.after(due).ok()??.day.to_string())
}

/// The day so many months after a day.
pub fn months_after(day: &str, months: i64) -> Option<String> {
    let day = read_date(day_part(day)).ok()?;
    Some(plus_months(day, months, MonthEnd::Last).ok()?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_days_between_two_dates_are_counted() {
        let start = parse_date("2026-01-01").expect("a date");
        let end = parse_date("2026-02-01").expect("a date");
        assert_eq!(end - start, 31);
    }

    #[test]
    fn a_timestamp_keeps_its_time_of_day() {
        let moment = parse_moment("2026-01-02T06:00:00").expect("a moment");
        let midnight = parse_moment("2026-01-02").expect("a moment");
        assert_eq!(moment - midnight, 6 * 3600);
    }

    #[test]
    fn a_bill_of_the_31st_is_due_on_the_31st_again_after_february() {
        let mut due = "2026-01-31".to_owned();
        let mut seen = Vec::new();
        for _ in 0..4 {
            due = next_due("2026-01-31", &due, "monthly").expect("a day");
            seen.push(due.clone());
        }
        assert_eq!(
            seen,
            ["2026-02-28", "2026-03-31", "2026-04-30", "2026-05-31"]
        );
    }

    #[test]
    fn each_frequency_moves_by_its_own_step() {
        for (since, frequency, next) in [
            ("2026-01-15", "weekly", "2026-01-22"),
            ("2026-01-15", "monthly", "2026-02-15"),
            ("2026-12-10", "monthly", "2027-01-10"),
            ("2026-11-15", "quarterly", "2027-02-15"),
            ("2026-06-30", "yearly", "2027-06-30"),
            ("2028-02-29", "yearly", "2029-02-28"),
        ] {
            assert_eq!(next_due(since, since, frequency).as_deref(), Some(next));
        }
        assert_eq!(next_due("2026-01-15", "2026-01-15", "hourly"), None);
        // an item from before the first day was kept is counted from the day it is due
        assert_eq!(
            next_due("", "2026-01-15", "monthly").as_deref(),
            Some("2026-02-15")
        );
    }

    #[test]
    fn a_day_that_does_not_exist_is_no_date() {
        assert!(parse_date("2026-02-30").is_none());
        assert!(parse_date("not a date").is_none());
    }
}

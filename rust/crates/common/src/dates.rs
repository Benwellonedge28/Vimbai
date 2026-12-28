#![forbid(unsafe_code)]
//! Calendar days, counted rather than subtracted.
//!
//! Four places in the workspace needed to know how many days lie between two business dates: the
//! subsidiary journals ageing a control account, treasury ageing a cash flow, the ledger kernel ageing
//! receivables, and the receivables provisions ageing a debtor. Each of them wrote the same closed-form
//! count out again, so a leap year fixed in one was not fixed in the others. The count lives here once.
//!
//! Dates arrive as text - `2026-01-31`, sometimes with a time and an offset behind it - and every one of
//! those services read the calendar day as written and ignored the clock, which is what happens here: the
//! day part is taken and the days are counted from it. A date that cannot be read has no day, so a caller
//! can tell a missing date from the epoch rather than being handed a silent zero.

use crate::temporal::{date_on_day, day_number, days_in_month, read_date, CivilDate, DatePeriod};
use crate::Money;

/// The calendar month written in a business date, with the day and time ignored.
pub fn month_of(date: &str) -> Option<String> {
    let date = date.trim();
    let mut parts = date.split('-');
    let year = parts.next()?;
    let month = parts.next()?;
    if year.len() != 4 || month.len() != 2 {
        return None;
    }
    if !year.chars().all(|digit| digit.is_ascii_digit())
        || !month.chars().all(|digit| digit.is_ascii_digit())
    {
        return None;
    }
    let month_number: u32 = month.parse().ok()?;
    if !(1..=12).contains(&month_number) {
        return None;
    }
    Some(format!("{year}-{month}"))
}

/// The days of a period that is closed as one: `2026-11` for a whole month, or `2026-07-15/2026-08-14`.
///
/// Every period has one name, so a whole month is not read when its two days are written. A period is never longer than 31 days.
pub fn period_days(period: &str) -> Option<DatePeriod> {
    let days = match period.split_once('/') {
        None => {
            let first = read_date(&format!("{period}-01")).ok()?;
            let last = days_in_month(first.year(), first.month()).ok()?;
            let last = CivilDate::new(first.year(), first.month(), last).ok()?;
            DatePeriod::new(first, last).ok()?
        }
        Some((first, last)) => {
            DatePeriod::new(read_date(first).ok()?, read_date(last).ok()?).ok()?
        }
    };
    (days.days() <= 31 && period_name(days) == period).then_some(days)
}

/// The month whose last day is in a period, such as June in 15 June to 14 July.
pub fn month_ending_in(days: DatePeriod) -> Option<String> {
    let (first, last) = (days.first(), days.last());
    let end = days_in_month(first.year(), first.month()).ok()?;
    let end = CivilDate::new(first.year(), first.month(), end).ok()?;
    (end <= last).then(|| format!("{:04}-{:02}", first.year(), first.month()))
}

/// The name [`period_days`] reads.
pub fn period_name(days: DatePeriod) -> String {
    let (first, last) = (days.first(), days.last());
    let month = (first.year(), first.month());
    let whole = first.day() == 1
        && month == (last.year(), last.month())
        && days_in_month(month.0, month.1) == Ok(last.day());
    if whole {
        format!("{:04}-{:02}", month.0, month.1)
    } else {
        format!("{first}/{last}")
    }
}

/// The day part of a date written `YYYY-MM-DD...`, as a count of days from 1970-01-01. A day the calendar does not have, such as
/// 31 February, is not a date. Until 2026-12-27 it was read as a day early in March.
pub fn day_of(value: &str) -> Option<i64> {
    let day = read_date(value.trim().get(..10)?).ok()?;
    Some(day.day_number())
}

/// The day a date or a moment was written on: `2026-01-31` of `2026-01-31T23:59:00`. Anything shorter is itself.
pub fn day_part(value: &str) -> &str {
    let text = value.trim();
    text.get(..10).unwrap_or(text)
}

/// Whether a record is dated on the first day of a period or later.
///
/// A date is compared with a day, never with a moment. One caller sends `2026-11-01`, another `2026-11-01T00:00:00.000`, and as
/// plain text the second is later than a sale of the first of November, which was then left out of its own month.
pub fn on_or_after(date: &str, first: &str) -> bool {
    day_part(date) >= day_part(first)
}

/// Whether a record is dated on the last day of a period or earlier, whatever the time of day.
pub fn on_or_before(date: &str, last: &str) -> bool {
    day_part(date) <= day_part(last)
}

/// Days from `earlier` to `later`, both written as dates. Negative when `later` is the first of the two.
pub fn days_between(later: &str, earlier: &str) -> Option<i64> {
    Some(day_of(later)? - day_of(earlier)?)
}

/// The date a count of days from 1970-01-01 lands on, written `YYYY-MM-DD`.
///
/// The inverse of [`day_of`], so a due date thirty days out can be written down rather than only measured.
pub fn date_of(days: i64) -> String {
    let (year, month, day) = date_on_day(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Days after a date, written back as a date: `30` days after `2026-01-31` is `2026-03-02`.
pub fn date_after(date: &str, days: i64) -> Option<String> {
    Some(date_of(day_of(date)? + days))
}

/// The years from the start of the day `first` to the end of the day `last`: three from 2024-01-01 to 2026-12-31. A part of
/// a year is counted in the days of that year. None have passed when `last` is before `first`.
pub fn years_through(first: &str, last: &str) -> Option<Money> {
    let (start, end) = (day_of(first)?, day_of(last)? + 1);
    if end <= start {
        return Some(Money::zero());
    }
    let (year, month, day) = date_on_day(start);
    let birthday = |after: i64| day_number(year + after, month, day);
    let mut whole = date_on_day(end).0 - year;
    if birthday(whole) > end {
        whole -= 1;
    }
    let days = Money::from_i64(end - birthday(whole));
    let of = Money::from_i64(birthday(whole + 1) - birthday(whole));
    Some(Money::from_i64(whole).plus(&days.over(&of)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_holds_its_first_and_its_last_day_however_they_are_written() {
        for first in [
            "2026-11-01",
            "2026-11-01T00:00:00.000",
            "2026-11-01T09:30:00Z",
        ] {
            assert!(on_or_after("2026-11-01", first), "{first}");
            assert!(on_or_after("2026-11-01T00:00:00", first), "{first}");
            assert!(!on_or_after("2026-10-31T23:59:59", first), "{first}");
        }
        for last in ["2026-11-30", "2026-11-30T00:00:00.000"] {
            assert!(on_or_before("2026-11-30T17:45:00", last), "{last}");
            assert!(on_or_before("2026-11-30", last), "{last}");
            assert!(!on_or_before("2026-12-01", last), "{last}");
        }
        assert_eq!(day_part(" 2026-11 "), "2026-11");
    }

    #[test]
    fn years_are_counted_from_birthday_to_birthday() {
        let years = |first, last| years_through(first, last).map(|years| years.to_fixed(4));
        assert_eq!(years("2024-01-01", "2026-12-31").unwrap(), "3.0000");
        assert_eq!(years("2025-07-01", "2026-12-31").unwrap(), "1.5041"); // 184 of 365 days
        assert_eq!(years("2024-02-29", "2025-02-28").unwrap(), "1.0000");
        assert_eq!(years("2026-05-01", "2026-04-30").unwrap(), "0.0000");
        assert_eq!(years("soon", "2026-04-30"), None);
    }

    #[test]
    fn days_are_counted_the_way_a_calendar_counts_them() {
        assert_eq!(days_between("2026-02-01", "2026-01-01"), Some(31));
        assert_eq!(days_between("2024-03-01", "2024-02-01"), Some(29));
        assert_eq!(days_between("2027-01-01", "2026-01-01"), Some(365));
        assert_eq!(days_between("2028-03-01", "2028-02-29"), Some(1));
        assert_eq!(days_between("2026-01-01", "2026-02-01"), Some(-31));
        assert_eq!(days_between("2026-01-01", "2026-01-01"), Some(0));
    }

    #[test]
    fn a_day_count_written_back_is_the_date_it_lands_on() {
        assert_eq!(date_of(day_of("2026-01-01").unwrap()), "2026-01-01");
        assert_eq!(date_of(day_of("2024-02-29").unwrap()), "2024-02-29");
        assert_eq!(date_after("2024-02-28", 1).as_deref(), Some("2024-02-29"));
        assert_eq!(date_after("2026-01-31", 30).as_deref(), Some("2026-03-02"));
        assert_eq!(date_after("2026-12-15", 30).as_deref(), Some("2027-01-14"));
        for day in [-20000i64, -1, 0, 1, 5000, 21000] {
            assert_eq!(day_of(&date_of(day)), Some(day));
        }
    }

    #[test]
    fn a_timestamp_is_read_as_its_calendar_day() {
        assert_eq!(day_of("2026-01-31T23:59:00+02:00"), day_of("2026-01-31"));
    }

    #[test]
    fn something_that_is_not_a_date_has_no_day() {
        assert_eq!(day_of(""), None);
        assert_eq!(day_of("not a date"), None);
        assert_eq!(day_of("2026-13-01"), None);
        assert_eq!(day_of("2026-02-31"), None);
        assert_eq!(day_of("2026-02-29"), None);
        assert_eq!(day_of("2026-04-31"), None);
        assert_eq!(day_of("+026-04-30"), None);
    }
}

/// The instant a moment was at, in seconds from 1970-01-01T00:00:00Z.
///
/// The rest of this module counts whole days, which is right for ageing a debtor and wrong for a till's takings: two
/// transactions on one afternoon are hours apart, and a report asked for a span has to be able to say so. This reads the
/// same dates with their clock, and accepts either form a caller may send:
///
/// * a number, which is already an instant - the engine stamps its own moments that way;
/// * text, `YYYY-MM-DD` on its own or with `THH:MM:SS`, and with `Z`, a `+HH:MM` / `-HH:MM` offset, or neither, in which
///   case the clock is read as written rather than being moved.
///
/// A moment that cannot be read has no instant, so a caller can tell a missing bound from the epoch.
pub fn instant_of(value: &str) -> Option<f64> {
    let text = value.trim();
    if let Ok(seconds) = text.parse::<f64>() {
        return seconds.is_finite().then_some(seconds);
    }
    let day = day_of(text)?;
    let behind = text.get(10..).unwrap_or("").trim_start_matches(['T', ' ']);
    // an offset is honoured rather than ignored: +02:00 is two hours EARLIER in UTC
    let (clock, offset) = split_offset(behind)?;
    let mut parts = clock.split(':');
    // a part that is left out is nought; one that is no number makes the whole moment unreadable
    let mut part = || match parts.next().map(str::trim) {
        None | Some("") => Some(0.0),
        Some(written) => written.parse::<f64>().ok(),
    };
    let (hours, minutes, seconds) = (part()?, part()?, part()?);
    let whole = |number: f64| number.fract() == 0.0;
    if !whole(hours) || !whole(minutes) || parts.next().is_some() {
        return None;
    }
    if !(0.0..60.0).contains(&minutes) || !(0.0..61.0).contains(&seconds) {
        return None;
    }
    let into_day = hours * 3_600.0 + minutes * 60.0 + seconds;
    // 24:00:00 is the end of the day
    if !(0.0..24.0).contains(&hours) && into_day != 86_400.0 {
        return None;
    }
    Some(day as f64 * 86_400.0 + into_day - offset as f64)
}

/// The first instant of the month after the one `seconds` falls in, as epoch seconds.
///
/// A rule that says "every month" means the calendar's months, not thirty days: a month-end rule that drifted by a day
/// each period would charge November's depreciation in December before long.
pub fn first_of_next_month(seconds: f64) -> f64 {
    let day = (seconds.floor() as i64).div_euclid(86_400);
    let date = date_of(day);
    let year: i64 = date
        .get(..4)
        .and_then(|part| part.parse().ok())
        .unwrap_or(1970);
    let month: i64 = date
        .get(5..7)
        .and_then(|part| part.parse().ok())
        .unwrap_or(1);
    let (year, month) = if month >= 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    instant_of(&format!("{year:04}-{month:02}-01")).unwrap_or(seconds + 2_678_400.0)
}

/// The month before the one `seconds` falls in, written as a period: `2026-11`.
pub fn month_before(seconds: f64) -> String {
    let day = (seconds.floor() as i64).div_euclid(86_400);
    let date = date_of(day);
    let year: i64 = date
        .get(..4)
        .and_then(|part| part.parse().ok())
        .unwrap_or(1970);
    let month: i64 = date
        .get(5..7)
        .and_then(|part| part.parse().ok())
        .unwrap_or(1);
    if month <= 1 {
        format!("{:04}-12", year - 1)
    } else {
        format!("{year:04}-{:02}", month - 1)
    }
}

/// The clock part and the offset behind it, in seconds; nothing when there is an offset that cannot be read.
fn split_offset(behind: &str) -> Option<(&str, i64)> {
    let trimmed = behind.trim_end_matches('Z');
    let Some(at) = trimmed.rfind(['+', '-']) else {
        return Some((trimmed, 0));
    };
    let (clock, tail) = trimmed.split_at(at);
    let (sign, written) = match tail.strip_prefix('-') {
        Some(written) => (-1, written),
        None => (1, tail.get(1..)?),
    };
    let (hours, minutes) = written
        .split_once(':')
        .or_else(|| written.split_at_checked(2))?;
    let number = |part: &str| part.trim().parse::<u32>().ok().map(i64::from);
    let (hours, minutes) = (
        number(hours)?,
        if minutes.is_empty() {
            0
        } else {
            number(minutes)?
        },
    );
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some((clock, sign * (hours * 3_600 + minutes * 60)))
}

#[cfg(test)]
mod instant_tests {
    use super::*;

    #[test]
    fn an_instant_is_seconds_and_text_reads_to_the_same_second() {
        // a number is already an instant
        assert_eq!(instant_of("1000"), Some(1000.0));
        // the epoch itself, written either way
        assert_eq!(instant_of("1970-01-01"), Some(0.0));
        assert_eq!(instant_of("1970-01-02T00:00:00Z"), Some(86_400.0));
        assert_eq!(instant_of("1970-01-01T01:30:15Z"), Some(5_415.0));
        // an offset moves the moment back to UTC rather than being ignored
        assert_eq!(instant_of("1970-01-01T02:00:00+02:00"), Some(0.0));
        assert_eq!(instant_of("1970-01-01T00:00:00-01:00"), Some(3_600.0));
        // two takings on one afternoon are NOT a day apart, which is the whole reason this exists
        assert_eq!(
            instant_of("2026-11-13T14:00:00Z"),
            Some(instant_of("2026-11-13T09:00:00Z").unwrap() + 18_000.0)
        );
        // a moment that cannot be read has no instant
        assert_eq!(instant_of("not a date"), None);
        assert_eq!(instant_of("2026-13-13"), None);
        for unreadable in [
            "NaN",
            "inf",
            "2026-11-13T9h30",
            "2026-11-13T09:xx:00Z",
            "2026-11-13T09:75:00Z",
            "2026-11-13T25:00:00Z",
            "2026-11-13T09:00:00+soon",
            "2026-02-31T09:00:00Z",
        ] {
            assert_eq!(instant_of(unreadable), None, "{unreadable}");
        }
        assert_eq!(instant_of("1970-01-01T02:00:00+0200"), Some(0.0));
        assert_eq!(instant_of("1970-01-01T24:00:00Z"), Some(86_400.0));
    }
}

/// The moment a count of seconds lands on, written `YYYY-MM-DDTHH:MM:SSZ`.
///
/// The inverse of [`instant_of`], so a figure the engine stamps as seconds can be handed to a caller that speaks dates.
/// Whole seconds only: a fraction is dropped rather than rounded, because rounding a moment forward can move it into the
/// next day at the end of a year.
pub fn written_at(seconds: f64) -> String {
    let whole = seconds.floor() as i64;
    let day = whole.div_euclid(86_400);
    let into_day = whole.rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        date_of(day),
        into_day / 3_600,
        (into_day % 3_600) / 60,
        into_day % 60
    )
}

#[cfg(test)]
mod written_tests {
    use super::*;

    #[test]
    fn a_moment_is_written_back_as_the_instant_it_came_from() {
        assert_eq!(written_at(0.0), "1970-01-01T00:00:00Z");
        assert_eq!(written_at(5_415.0), "1970-01-01T01:30:15Z");
        // a fraction is dropped, never rounded into the next day
        assert_eq!(written_at(86_399.9), "1970-01-01T23:59:59Z");
        // and it reads back to itself
        for seconds in [0.0, 1_000.0, 1_790_000_000.0] {
            assert_eq!(instant_of(&written_at(seconds)), Some(seconds));
        }
    }
}

#[cfg(test)]
mod period_tests {
    use super::*;

    #[test]
    fn a_period_has_one_name() {
        for name in [
            "2026-11",
            "2028-02",
            "2026-07-15/2026-08-14",
            "2027-08-01/2027-08-14",
            "2026-12-31/2027-01-30",
        ] {
            let days = period_days(name).expect("a period");
            assert_eq!(period_name(days), name);
        }
        let ending = |name| month_ending_in(period_days(name).expect("a period"));
        assert_eq!(ending("2026-11").as_deref(), Some("2026-11"));
        assert_eq!(ending("2026-06-15/2026-07-14").as_deref(), Some("2026-06"));
        assert_eq!(ending("2027-08-01/2027-08-14"), None);
        for wrong in [
            "2026",
            "2026-13",
            "26-11",
            "",
            "2026-11-01/2026-11-30",
            "2026-08-14/2026-07-15",
            "2026-07-15/2026-08-15",
            "2026-07-15",
            "2026-07-15/",
            "2026-02-30/2026-03-01",
            " 2026-11",
        ] {
            assert_eq!(period_days(wrong), None, "{wrong}");
        }
    }
}

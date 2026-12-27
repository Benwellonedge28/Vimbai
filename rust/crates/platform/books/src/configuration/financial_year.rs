//! When a Book's financial years start.
//!
//! A Book that never said has years from January to December. It may say otherwise at any time, and may change it later: years from
//! before the change stay as they were.

use serde_json::{json, Value};

use vimbai_calendar::civil::Month;
use vimbai_calendar::fiscal::patterns::MonthYear;
use vimbai_calendar::fiscal::{DaysBetween, FiscalCalendar, Pattern, Transition};
use vimbai_calendar::CalendarError;
use vimbai_common::hash::sha256_hex;
use vimbai_common::temporal::read_date;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, BOOK_YEAR_CHANGE};

const SHORT: &str = "short_year";
const JOIN: &str = "join_year_before";

/// A mistake in what was asked, in words for a person.
pub fn said(error: CalendarError) -> StoreError {
    refused(&match error {
        CalendarError::Definition(what) => format!("This financial year cannot be: {what}."),
        other => format!("{other}."),
    })
}

fn stated(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows = Records::new(graph, BOOK_YEAR_CHANGE).every(scope)?;
    rows.sort_by_key(|row| row["position"].as_u64());
    Ok(rows)
}

/// The Book's financial years. A Book whose changes cannot be read is an error, because its years are then not known.
pub fn financial_years(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<FiscalCalendar, StoreError> {
    let mut calendar = FiscalCalendar::new(Pattern::CALENDAR);
    for row in stated(graph, scope)? {
        apply(&mut calendar, &row).map_err(|_| {
            StoreError::Graph("the financial years of this Book cannot be read".into())
        })?;
    }
    Ok(calendar)
}

fn apply(calendar: &mut FiscalCalendar, row: &Value) -> Result<(), StoreError> {
    let first_month = row["first_month"]
        .as_u64()
        .and_then(|one| u8::try_from(one).ok());
    let first_month = first_month
        .ok_or_else(|| refused("Say with which month the year starts, from 1 to 12."))?;
    let day = match &row["day"] {
        Value::Null => Some(1),
        said => said.as_u64().and_then(|one| u8::try_from(one).ok()),
    };
    let day =
        day.ok_or_else(|| refused("Say on which day of the month the year starts, from 1 to 31."))?;
    let rule = MonthYear::starting(first_month, day).map_err(said)?;
    let pattern = Pattern::Months(rule);
    let starts = field(row, "starts");
    if starts.is_empty() {
        *calendar = FiscalCalendar::new(pattern);
        return Ok(());
    }
    let from = match read_date(starts) {
        Ok(day) => day,
        // a month alone is enough, because the day is known
        Err(_) => {
            let month = Month::read(starts).map_err(|_| {
                refused("starts has to be the first day of the first new year, such as 2027-07-15.")
            })?;
            rule.start_in(month).map_err(said)?
        }
    };
    if from.month() != first_month || rule.start_in(Month::of(from).map_err(said)?) != Ok(from) {
        return Err(refused(&format!(
            "The first new year has to start on day {day} of month {first_month}, and {from} is another day."
        )));
    }
    let between = match field(row, "days_between") {
        SHORT => Some(DaysBetween::ShortYear),
        JOIN => Some(DaysBetween::JoinYearBefore),
        "" => None,
        _ => {
            return Err(refused(
                "days_between has to be short_year or join_year_before.",
            ))
        }
    };
    let days_left = {
        let before = from.plus_days(-1).map_err(|error| said(error.into()))?;
        let running = calendar.year_on(before).map_err(said)?;
        running.days().last() != before
    };
    if days_left && between.is_none() {
        return Err(refused(
            "Some days lie between the last full year and the first new one. Say in days_between whether they are a short_year of their own or join_year_before.",
        ));
    }
    calendar
        .change(Transition {
            from,
            pattern,
            between: between.unwrap_or(DaysBetween::ShortYear),
        })
        .map_err(said)
}

/// What a request for other years would make, with nothing written.
pub struct YearChange {
    pub years: FiscalCalendar,
    record: Value,
}

/// `first_month` is 1 to 12 and `day` any day of it, or the 1st when it is not said. Without `starts` the Book has always had such years.
/// With it, such as `2027-07-15`, they begin there.
pub fn proposed_change(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<YearChange, StoreError> {
    let number = |key: &str| match &payload[key] {
        Value::String(text) => text.trim().parse::<u64>().map(Value::from),
        other => Ok(other.clone()),
    };
    // what is not a number is refused below, in words
    let unreadable = |_| json!("");
    let mut record = json!({
        "first_month": number("first_month").unwrap_or_else(unreadable),
        "day": number("day").unwrap_or_else(unreadable),
        "starts": text(payload, "starts").trim(),
        "days_between": text(payload, "days_between").trim(),
        "reason": text(payload, "reason").trim(),
    });
    let mut years = financial_years(graph, scope)?;
    apply(&mut years, &record)?;
    record["position"] = json!(stated(graph, scope)?.len());
    Ok(YearChange { years, record })
}

/// Writes it down. Of two people who change it at the same moment, one is told to look again.
pub fn record_change(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    change: YearChange,
    changed_at: &str,
) -> Result<FiscalCalendar, StoreError> {
    let mut record = change.record;
    let named = sha256_hex(format!("{}\n{}", scope.book_id, record["position"]).as_bytes());
    record["id"] = json!(format!("year-{}", &named[..32]));
    record["changed_at"] = json!(changed_at);
    record["changed_by"] = json!(scope.user_id);
    let rows = Records::new(graph, BOOK_YEAR_CHANGE);
    match rows.create(scope, &record) {
        Ok(_) => Ok(change.years),
        Err(error) => match rows.get(scope, field(&record, "id")) {
            Ok(_) => Err(StoreError::Conflict(
                "Somebody else changed the financial year at the same moment. Look at it again first.".into(),
            )),
            Err(_) => Err(error),
        },
    }
}

/// Every change, oldest first, as it was asked for.
pub fn changes(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let rows = stated(graph, scope)?;
    let keys = [
        "first_month",
        "day",
        "starts",
        "days_between",
        "reason",
        "changed_at",
        "changed_by",
    ];
    Ok(rows
        .iter()
        .map(|row| {
            keys.iter()
                .map(|key| ((*key).to_owned(), row[*key].clone()))
                .collect()
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    fn change(
        graph: &MemoryGraph,
        scope: &BookScope,
        asked: Value,
    ) -> Result<FiscalCalendar, StoreError> {
        let proposed = proposed_change(graph, scope, &asked)?;
        record_change(graph, scope, proposed, "2026-12-27")
    }

    fn year_on(graph: &MemoryGraph, scope: &BookScope, day: &str) -> String {
        let years = financial_years(graph, scope).expect("years");
        let year = years
            .year_on(read_date(day).expect("a day"))
            .expect("a year");
        format!(
            "{} {} {}",
            year.name(),
            year.days().first(),
            year.days().last()
        )
    }

    #[test]
    fn a_book_has_calendar_years_until_it_says_otherwise() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        assert_eq!(
            year_on(&graph, &scope, "2026-08-01"),
            "2026 2026-01-01 2026-12-31"
        );
        change(&graph, &scope, json!({"first_month": 7})).expect("changed");
        assert_eq!(
            year_on(&graph, &scope, "2026-08-01"),
            "2027 2026-07-01 2027-06-30"
        );
        change(&graph, &scope, json!({"first_month": "4"})).expect("changed");
        assert_eq!(
            year_on(&graph, &scope, "2026-08-01"),
            "2027 2026-04-01 2027-03-31"
        );
        let other = BookScope::new("user-1", "book-2");
        assert_eq!(
            year_on(&graph, &other, "2026-08-01"),
            "2026 2026-01-01 2026-12-31"
        );
        assert_eq!(changes(&graph, &scope).expect("changes").len(), 2);
    }

    #[test]
    fn a_year_may_start_on_any_day_of_a_month() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        change(&graph, &scope, json!({"first_month": 4, "day": 6})).expect("changed");
        assert_eq!(
            year_on(&graph, &scope, "2026-04-05"),
            "2026 2025-04-06 2026-04-05"
        );
        // a month alone is enough, because the day is known
        for starts in ["2026-10", "2027-10-31"] {
            let asked = json!({"first_month": 10, "day": "31", "starts": starts, "days_between": "short_year"});
            change(&graph, &scope, asked).expect("changed");
        }
        assert_eq!(
            year_on(&graph, &scope, "2026-10-30"),
            "2026-10 2026-04-06 2026-10-30"
        );
        assert_eq!(
            year_on(&graph, &scope, "2027-11-01"),
            "2028 2027-10-31 2028-10-30"
        );
    }

    #[test]
    fn months_between_two_kinds_of_year_have_to_go_somewhere() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let asked = json!({"first_month": 7, "starts": "2027-07"});
        let error = change(&graph, &scope, asked.clone()).expect_err("not said");
        assert!(error.to_string().contains("days_between"), "{error}");
        let mut asked = asked;
        asked["days_between"] = json!("short_year");
        change(&graph, &scope, asked).expect("changed");
        assert_eq!(
            year_on(&graph, &scope, "2026-05-05"),
            "2026 2026-01-01 2026-12-31"
        );
        assert_eq!(
            year_on(&graph, &scope, "2027-05-05"),
            "2027 2027-01-01 2027-06-30"
        );
        assert_eq!(
            year_on(&graph, &scope, "2027-08-05"),
            "2028 2027-07-01 2028-06-30"
        );
    }

    #[test]
    fn a_change_that_cannot_be_is_refused_and_not_kept() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        for wrong in [
            json!({}),
            json!({"first_month": 13}),
            json!({"first_month": 0}),
            json!({"first_month": 7, "starts": "2027-08"}),
            json!({"first_month": 7, "starts": "July"}),
            json!({"first_month": 7, "day": 32}),
            json!({"first_month": 7, "day": "x"}),
            json!({"first_month": 2, "day": 30}),
            json!({"first_month": 7, "day": 15, "starts": "2027-07-01"}),
            json!({"first_month": 7, "starts": "2027-07", "days_between": "lost"}),
        ] {
            let error = change(&graph, &scope, wrong.clone()).expect_err("refused");
            assert!(matches!(error, StoreError::Invalid(_)), "{wrong}: {error}");
        }
        assert!(changes(&graph, &scope).expect("changes").is_empty());
    }

    #[test]
    fn of_two_changes_at_the_same_moment_one_is_told_to_look_again() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let one = proposed_change(&graph, &scope, &json!({"first_month": 7})).expect("one");
        let other = proposed_change(&graph, &scope, &json!({"first_month": 4})).expect("other");
        record_change(&graph, &scope, one, "2026-12-27").expect("changed");
        let late = record_change(&graph, &scope, other, "2026-12-27").expect_err("too late");
        assert!(matches!(late, StoreError::Conflict(_)));
    }
}

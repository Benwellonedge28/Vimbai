//! The days a Book's business works: its week, its holidays, and the days it opens all the same.
//!
//! Nothing is taken for granted. A Book that never said which days it works has no working days, and whoever asks is told so. No list of a
//! country's holidays comes with Vimbai: the business writes down its own.

use serde_json::{json, Value};

use vimbai_calendar::business_days::{BusinessCalendar, WorkingWeek};
use vimbai_calendar::civil::Weekday;
use vimbai_calendar::holidays::rules::{
    CalendarDay, Easter, FixedDate, Tradition, WeekdayOccurrence, Which,
};
use vimbai_calendar::holidays::{HolidayDefinition, Moved, Rule};
use vimbai_calendar::systems::CalendarSystem;
use vimbai_calendar::CalendarError;
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, BOOK_WORKING_DAYS};

const WEEK: &str = "week";
const HOLIDAY: &str = "holiday";
const OPEN_DAY: &str = "open_day";

/// A mistake in what was asked, in words for a person.
pub fn said(error: CalendarError) -> StoreError {
    refused(&match error {
        CalendarError::Definition(what) => format!("That cannot be: {what}."),
        other => format!("{other}."),
    })
}

/// What was written down and not taken away, oldest first.
pub fn stated(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows = Records::new(graph, BOOK_WORKING_DAYS).every(scope)?;
    rows.retain(|row| field(row, "removed_at").is_empty());
    rows.sort_by(|one, other| {
        let place = |row: &Value| (field(row, "from").to_owned(), field(row, "id").to_owned());
        place(one).cmp(&place(other))
    });
    Ok(rows)
}

/// The Book's working days, or nothing when it never said which days of the week it works.
pub fn working_days(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Option<BusinessCalendar>, StoreError> {
    let unreadable = |_| StoreError::Graph("the working days of this Book cannot be read".into());
    let rows = stated(graph, scope)?;
    let mut calendar: Option<BusinessCalendar> = None;
    for row in rows.iter().filter(|row| field(row, "kind") == WEEK) {
        let week = week_of(row).map_err(unreadable)?;
        let from = field(row, "from");
        match &mut calendar {
            // the first week counts for every day before it as well
            None => calendar = Some(BusinessCalendar::new(week)),
            Some(running) => running.change_week(day_of(from).map_err(unreadable)?, week),
        }
    }
    let Some(mut calendar) = calendar else {
        return Ok(None);
    };
    for row in &rows {
        match field(row, "kind") {
            HOLIDAY => calendar.add_holiday(holiday_of(row).map_err(unreadable)?),
            OPEN_DAY => {
                let day = day_of(field(row, "date")).map_err(unreadable)?;
                calendar.open_on(day, field(row, "name"));
            }
            _ => {}
        }
    }
    Ok(Some(calendar))
}

fn day_of(written: &str) -> Result<CivilDate, StoreError> {
    read_date(written.trim()).map_err(|_| refused("Write the day like 2027-04-18."))
}

fn weekday_of(name: &str) -> Result<Weekday, StoreError> {
    Weekday::read(name).ok_or_else(|| refused("Name a day of the week in full, such as Monday."))
}

fn week_of(row: &Value) -> Result<WorkingWeek, StoreError> {
    let names = field(row, "days").split(',').filter(|one| !one.is_empty());
    let days = names.map(weekday_of).collect::<Result<Vec<_>, _>>()?;
    WorkingWeek::new(&days).map_err(said)
}

/// A whole number that may be written as text. Nothing when it was not given.
fn whole<T: TryFrom<i64>>(row: &Value, key: &str) -> Result<Option<T>, StoreError> {
    let number = match &row[key] {
        Value::Null => return Ok(None),
        Value::String(text) if text.trim().is_empty() => return Ok(None),
        Value::String(text) => text.trim().parse::<i64>().ok(),
        other => other.as_i64(),
    };
    match number.and_then(|one| T::try_from(one).ok()) {
        Some(number) => Ok(Some(number)),
        None => Err(refused(&format!(
            "{key} is not a number that can be used here."
        ))),
    }
}

fn needed<T: TryFrom<i64>>(row: &Value, key: &str) -> Result<T, StoreError> {
    whole(row, key)?.ok_or_else(|| refused(&format!("Say {key} as well.")))
}

fn holiday_of(row: &Value) -> Result<HolidayDefinition, StoreError> {
    let name = field(row, "name").trim();
    if name.is_empty() {
        return Err(refused("Say what the holiday is called."));
    }
    let rule = match field(row, "rule") {
        "each_year" => Rule::EachYear(
            FixedDate::new(needed(row, "month")?, needed(row, "day")?).map_err(said)?,
        ),
        "weekday" => {
            let which = match field(row, "which") {
                "first" => Which::First,
                "second" => Which::Second,
                "third" => Which::Third,
                "fourth" => Which::Fourth,
                "last" => Which::Last,
                _ => {
                    return Err(refused(
                        "which has to be first, second, third, fourth or last.",
                    ))
                }
            };
            let weekday = weekday_of(field(row, "weekday"))?;
            let after = whole(row, "days_after")?.unwrap_or(0);
            let month = needed(row, "month")?;
            Rule::Weekday(WeekdayOccurrence::new(month, weekday, which, after).map_err(said)?)
        }
        "easter" => {
            let tradition = match field(row, "tradition") {
                "western" => Tradition::Western,
                "orthodox" => Tradition::Orthodox,
                _ => return Err(refused("tradition has to be western or orthodox.")),
            };
            let after = whole(row, "days_after")?.unwrap_or(0);
            Rule::Easter(Easter::new(tradition, after).map_err(said)?)
        }
        "other_calendar" => {
            let system = CalendarSystem::find(field(row, "calendar"))
                .ok_or_else(|| refused("Say which calendar, such as ethiopian or umm_al_qura."))?;
            let after = whole(row, "days_after")?.unwrap_or(0);
            let (month, day) = (needed(row, "month")?, needed(row, "day")?);
            Rule::OtherCalendar(CalendarDay::new(system, month, day, after).map_err(said)?)
        }
        "once" => Rule::Once(day_of(field(row, "date"))?),
        _ => {
            return Err(refused(
                "rule has to be each_year, weekday, easter, other_calendar or once.",
            ))
        }
    };
    let moved = match field(row, "moved") {
        "" | "never" => Moved::Never,
        "from_sunday" => Moved::ToNext(Some(Weekday::Sunday)),
        "next" => Moved::ToNext(None),
        "nearest" => Moved::ToNearest,
        _ => {
            return Err(refused(
                "moved has to be never, from_sunday, next or nearest.",
            ))
        }
    };
    let (first_year, last_year) = (whole(row, "first_year")?, whole(row, "last_year")?);
    if first_year.is_some_and(|first: u16| last_year.is_some_and(|last| last < first)) {
        return Err(refused("The last year is before the first."));
    }
    Ok(HolidayDefinition {
        name: name.to_owned(),
        rule,
        moved,
        first_year,
        last_year,
    })
}

fn write(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut row: Value,
    now: &str,
) -> Result<Value, StoreError> {
    row["id"] = json!(vimbai_common::ids::service_id());
    row["stated_at"] = json!(now);
    row["stated_by"] = json!(scope.user_id);
    Records::new(graph, BOOK_WORKING_DAYS).create(scope, &row)
}

/// The days of the week the business works, from a day on. The first time it holds for every day before as well.
pub fn state_week(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    now: &str,
) -> Result<Value, StoreError> {
    let names: Vec<String> = match &payload["days"] {
        Value::Array(days) => days
            .iter()
            .map(|day| day.as_str().unwrap_or_default().trim().to_owned())
            .collect(),
        _ => Vec::new(),
    };
    let from = match text(payload, "from").trim() {
        "" => day_of(now)?,
        given => day_of(given)?,
    };
    let days = names
        .iter()
        .map(|name| weekday_of(name))
        .collect::<Result<Vec<_>, _>>()?;
    let week = WorkingWeek::new(&days).map_err(said)?;
    let names: Vec<&str> = week.days().into_iter().map(Weekday::name).collect();
    let from = from.to_string();
    // said again for the same day, the week before was a mistake
    for row in stated(graph, scope)? {
        if field(&row, "kind") == WEEK && field(&row, "from") == from {
            take_away(graph, scope, field(&row, "id"), now)?;
        }
    }
    let row = json!({"kind": WEEK, "days": names.join(","), "from": from});
    write(graph, scope, row, now)
}

pub fn state_holiday(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    now: &str,
) -> Result<Value, StoreError> {
    let mut row = json!({"kind": HOLIDAY, "name": text(payload, "name").trim()});
    for key in [
        "rule",
        "weekday",
        "which",
        "tradition",
        "calendar",
        "date",
        "moved",
    ] {
        row[key] = json!(text(payload, key).trim());
    }
    for key in ["month", "day", "days_after", "first_year", "last_year"] {
        row[key] = json!(whole::<i64>(payload, key)?);
    }
    holiday_of(&row)?;
    let same = |held: &Value| {
        let keys = ["kind", "name", "rule", "date", "first_year", "last_year"];
        keys.iter().all(|key| held[*key] == row[*key])
    };
    if stated(graph, scope)?.iter().any(same) {
        return Err(StoreError::Conflict(format!(
            "{} is already a holiday of this Book.",
            field(&row, "name")
        )));
    }
    write(graph, scope, row, now)
}

/// A day the business opens although it would be closed.
pub fn state_open_day(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    now: &str,
) -> Result<Value, StoreError> {
    let date = day_of(&text(payload, "date"))?.to_string();
    let held = stated(graph, scope)?;
    if held
        .iter()
        .any(|row| field(row, "kind") == OPEN_DAY && field(row, "date") == date)
    {
        return Err(StoreError::Conflict(format!(
            "{date} is already a day this Book opens."
        )));
    }
    let row = json!({"kind": OPEN_DAY, "date": date, "name": text(payload, "name").trim()});
    write(graph, scope, row, now)
}

/// The row stays, with who took it away.
pub fn take_away(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    now: &str,
) -> Result<Value, StoreError> {
    let rows = Records::new(graph, BOOK_WORKING_DAYS);
    let held = rows.get(scope, id)?;
    if !field(&held, "removed_at").is_empty() {
        return Err(StoreError::NotFound);
    }
    let gone = json!({"removed_at": now, "removed_by": scope.user_id});
    rows.update(scope, id, &gone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_calendar::business_days::WorkingDays;
    use vimbai_store::fake::MemoryGraph;

    const TODAY: &str = "2026-12-27";

    fn book() -> (MemoryGraph, BookScope) {
        (MemoryGraph::new(), BookScope::new("user-1", "book-1"))
    }

    fn week(graph: &MemoryGraph, scope: &BookScope, days: &[&str], from: &str) {
        let asked = json!({"days": days, "from": from});
        state_week(graph, scope, &asked, TODAY).expect("stated");
    }

    const FIVE: [&str; 5] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

    fn works(graph: &MemoryGraph, scope: &BookScope, day: &str) -> bool {
        let days = working_days(graph, scope).expect("read").expect("known");
        days.is_working(read_date(day).expect("a day"))
            .expect("a day")
    }

    #[test]
    fn a_book_that_never_said_has_no_working_days_and_nobody_elses() {
        let (graph, scope) = book();
        assert!(working_days(&graph, &scope).expect("read").is_none());
        week(&graph, &scope, &FIVE, "");
        assert!(!works(&graph, &scope, "2020-01-04"));
        let other = BookScope::new("user-1", "book-2");
        assert!(working_days(&graph, &other).expect("read").is_none());
    }

    #[test]
    fn a_later_week_leaves_the_days_before_it() {
        let (graph, scope) = book();
        week(&graph, &scope, &FIVE, "2026-01-01");
        week(&graph, &scope, &["monday", "Saturday"], "2027-01-01");
        assert!(!works(&graph, &scope, "2026-12-26") && works(&graph, &scope, "2027-01-02"));
        // said again for the same day
        week(&graph, &scope, &FIVE, "2027-01-01");
        assert!(!works(&graph, &scope, "2027-01-02"));
    }

    #[test]
    fn every_kind_of_holiday_is_kept_and_can_be_taken_away() {
        let (graph, scope) = book();
        week(&graph, &scope, &FIVE, "");
        let holidays = [
            (
                json!({"name": "Independence Day", "rule": "each_year", "month": "4", "day": 18, "moved": "next"}),
                "2026-04-20",
            ),
            (
                json!({"name": "Heroes' Day", "rule": "weekday", "month": 8, "weekday": "Monday", "which": "second"}),
                "2026-08-10",
            ),
            (
                json!({"name": "Defence Forces Day", "rule": "weekday", "month": 8, "weekday": "Monday", "which": "second", "days_after": 1}),
                "2026-08-11",
            ),
            (
                json!({"name": "Good Friday", "rule": "easter", "tradition": "western", "days_after": -2}),
                "2026-04-03",
            ),
            (
                json!({"name": "Eid", "rule": "once", "date": "2026-03-20"}),
                "2026-03-20",
            ),
        ];
        for (asked, day) in &holidays {
            assert!(works(&graph, &scope, day), "{day}");
            let kept = state_holiday(&graph, &scope, asked, TODAY).expect("stated");
            assert!(!works(&graph, &scope, day), "{day}");
            assert!(matches!(
                state_holiday(&graph, &scope, asked, TODAY),
                Err(StoreError::Conflict(_))
            ));
            let id = field(&kept, "id");
            take_away(&graph, &scope, id, TODAY).expect("taken away");
            assert!(works(&graph, &scope, day), "{day}");
            assert!(take_away(&graph, &scope, id, TODAY).is_err());
        }
    }

    #[test]
    fn a_day_the_business_opens_all_the_same() {
        let (graph, scope) = book();
        week(&graph, &scope, &FIVE, "");
        let asked = json!({"date": "2026-12-26", "name": "Sale"});
        state_open_day(&graph, &scope, &asked, TODAY).expect("stated");
        assert!(works(&graph, &scope, "2026-12-26"));
        assert!(state_open_day(&graph, &scope, &asked, TODAY).is_err());
    }

    #[test]
    fn what_cannot_be_is_refused_and_not_kept() {
        let (graph, scope) = book();
        for wrong in [
            json!({}),
            json!({"days": []}),
            json!({"days": ["Mon"]}),
            json!({"days": ["Monday"], "from": "soon"}),
        ] {
            assert!(
                matches!(
                    state_week(&graph, &scope, &wrong, TODAY),
                    Err(StoreError::Invalid(_))
                ),
                "{wrong}"
            );
        }
        for wrong in [
            json!({"rule": "each_year", "month": 4, "day": 18}),
            json!({"name": "A", "rule": "each_year", "month": 4}),
            json!({"name": "A", "rule": "each_year", "month": 2, "day": 30}),
            json!({"name": "A", "rule": "each_year", "month": 4, "day": "x"}),
            json!({"name": "A", "rule": "each_year", "month": 4, "day": 18, "moved": "back"}),
            json!({"name": "A", "rule": "each_year", "month": 4, "day": 18, "first_year": 2027, "last_year": 2026}),
            json!({"name": "A", "rule": "weekday", "month": 8, "weekday": "Monday", "which": "fifth"}),
            json!({"name": "A", "rule": "easter", "tradition": "other"}),
            json!({"name": "A", "rule": "once", "date": "2026-02-30"}),
            json!({"name": "A", "rule": "moon"}),
        ] {
            assert!(
                matches!(
                    state_holiday(&graph, &scope, &wrong, TODAY),
                    Err(StoreError::Invalid(_))
                ),
                "{wrong}"
            );
        }
        assert!(stated(&graph, &scope).expect("read").is_empty());
    }
}

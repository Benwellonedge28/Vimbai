//! The working days and holidays of a Book: what they are, and what one day is.

use serde_json::{json, Value};

use vimbai_books::configuration::working_days::{
    said, state_holiday, state_open_day, state_week, stated, take_away, working_days,
};
use vimbai_calendar::business_days::{Day, WorkingDays};
use vimbai_calendar::civil::Weekday;
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, StoreError};

fn day_asked(query: &Value, today: &str) -> Result<CivilDate, StoreError> {
    let asked = text(query, "date");
    let day = if asked.trim().is_empty() {
        today
    } else {
        asked.trim()
    };
    read_date(day).map_err(|_| refused("Write the date like 2026-12-27."))
}

/// `GET /accounting/working-days`: the week, the holidays of a year by day, and everything that was written down.
///
/// `week` is null for a Book that never said which days it works.
pub fn calendar(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let day = day_asked(query, today)?;
    let year = match text(query, "year").trim() {
        "" => day.year(),
        given => given
            .parse::<u16>()
            .ok()
            .filter(|year| (1..=9999).contains(year))
            .ok_or_else(|| refused("Write the year like 2027."))?,
    };
    let known = working_days(graph, scope)?;
    let week = known.as_ref().map(|days| {
        let week = days.week_on(day).days().into_iter();
        week.map(Weekday::name).collect::<Vec<_>>()
    });
    let holidays = match &known {
        None => Vec::new(),
        Some(days) => days.holidays_in(year).map_err(said)?,
    };
    let rows = stated(graph, scope)?;
    let of = |kind: &str| {
        let mut own = rows.clone();
        own.retain(|row| field(row, "kind") == kind);
        own
    };
    let weeks: Vec<Value> = of("week")
        .iter()
        .map(|row| {
            let days: Vec<&str> = field(row, "days").split(',').collect();
            json!({"id": row["id"], "from": row["from"], "days": days})
        })
        .collect();
    Ok(json!({
        "week": week,
        "weeks": weeks,
        "year": year,
        "holidays": holidays.iter().map(|one| json!({
            "name": one.name,
            "date": one.day.to_string(),
            "weekday": Weekday::of(one.day).name(),
            "moved_from": one.moved_from.map(|day| day.to_string()),
            "can_differ": one.can_differ,
        })).collect::<Vec<_>>(),
        "rules": of("holiday"),
        "open_days": of("open_day"),
    }))
}

/// `GET /accounting/working-days/day`: what one day is, the working days beside it, and the day so many working days later.
pub fn day(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let day = day_asked(query, today)?;
    let count = match text(query, "working_days").trim() {
        "" => None,
        given => Some(
            given
                .parse::<i64>()
                .map_err(|_| refused("working_days has to be a whole number, such as 10."))?,
        ),
    };
    let mut answer = json!({
        "date": day.to_string(),
        "weekday": Weekday::of(day).name(),
        "working": null,
        "why": "This Book has not said which days it works.",
        "next_working_day": null,
        "previous_working_day": null,
        "after_working_days": null,
    });
    let Some(days) = working_days(graph, scope)? else {
        return Ok(answer);
    };
    let (working, why) = match days.day(day).map_err(said)? {
        Day::Working => (true, String::new()),
        Day::OpenAnyway(why) if why.is_empty() => (true, "Open all the same".into()),
        Day::OpenAnyway(why) => (true, why),
        Day::Rest(weekday) => (false, format!("{} is not a working day", weekday.name())),
        Day::Holiday(one) => match one.moved_from {
            None if one.can_differ => (false, format!("{}, expected", one.name)),
            None => (false, one.name),
            Some(from) => (false, format!("{}, moved from {from}", one.name)),
        },
    };
    answer["working"] = json!(working);
    answer["why"] = json!(why);
    let written = |day: CivilDate| json!(day.to_string());
    answer["next_working_day"] = written(days.on_or_after(day).map_err(said)?);
    answer["previous_working_day"] = written(days.on_or_before(day).map_err(said)?);
    if let Some(count) = count {
        answer["after_working_days"] = written(days.plus_working_days(day, count).map_err(said)?);
    }
    Ok(answer)
}

fn then_shown(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    today: &str,
    written: Result<Value, StoreError>,
) -> Result<Value, StoreError> {
    written.and_then(|_| calendar(graph, scope, &json!({}), today))
}

/// `POST /accounting/working-days`: the days of the week the business works, from a day on.
pub fn change_week(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let written = state_week(graph, scope, payload, today);
    then_shown(graph, scope, today, written)
}

/// `POST /accounting/working-days/holidays`: one more holiday.
pub fn add_holiday(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let written = state_holiday(graph, scope, payload, today);
    then_shown(graph, scope, today, written)
}

/// `POST /accounting/working-days/open-days`: a day the business opens although it would be closed.
pub fn add_open_day(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let written = state_open_day(graph, scope, payload, today);
    then_shown(graph, scope, today, written)
}

/// `DELETE /accounting/working-days/{id}`: something that was written down by mistake.
pub fn remove(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    today: &str,
) -> Result<Value, StoreError> {
    let written = take_away(graph, scope, id, today);
    then_shown(graph, scope, today, written)
}

//! The clock a Book lives by.
//!
//! Which day it is depends on where one is. A Book says its time zone, and its "today" and the end of its month follow that clock. A Book that
//! never said has universal time, the time of London in winter. Days that were written down do not change when the zone does.

use serde_json::{json, Value};

use vimbai_calendar::timezones::{names, version, TimeZone};
use vimbai_common::temporal::{CivilDate, Instant};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, BOOK_TIME_ZONE};

const UNIVERSAL: &str = "Etc/UTC";

fn stated(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows = Records::new(graph, BOOK_TIME_ZONE).every(scope)?;
    rows.sort_by_key(|row| row["position"].as_u64());
    Ok(rows)
}

fn zone_of(rows: &[Value]) -> Result<TimeZone, StoreError> {
    let name = rows.last().map_or(UNIVERSAL, |row| field(row, "time_zone"));
    TimeZone::find(name)
        .map_err(|_| StoreError::Graph("the time zone of this Book cannot be read".into()))
}

/// A Book whose zone cannot be read is an error, because its day is then not known.
pub fn time_zone(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<TimeZone, StoreError> {
    zone_of(&stated(graph, scope)?)
}

fn no_day(_: impl std::fmt::Display) -> StoreError {
    StoreError::Graph("the clock of this computer gives no day".into())
}

/// The day it is for the Book at a moment.
pub fn day_at(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    now: Instant,
) -> Result<CivilDate, StoreError> {
    time_zone(graph, scope)?.day_at(now).map_err(no_day)
}

/// How many seconds the Book's clock is ahead of universal time.
pub fn seconds_ahead(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    now: Instant,
) -> Result<i64, StoreError> {
    time_zone(graph, scope)?.offset_at(now).map_err(no_day)
}

/// `+02:00`, with seconds only for the old times that had them.
fn written(ahead: i64) -> String {
    let sign = if ahead < 0 { '-' } else { '+' };
    let size = ahead.unsigned_abs();
    let (hours, minutes, seconds) = (size / 3_600, size / 60 % 60, size % 60);
    match seconds {
        0 => format!("{sign}{hours:02}:{minutes:02}"),
        _ => format!("{sign}{hours:02}:{minutes:02}:{seconds:02}"),
    }
}

fn clock(zone: &TimeZone, now: Instant) -> Result<Value, StoreError> {
    let ahead = zone.offset_at(now).map_err(no_day)?;
    Ok(json!({
        "time_zone": zone.name(),
        "date": zone.day_at(now).map_err(no_day)?.to_string(),
        "time": zone.time_at(now).map_err(no_day)?,
        "ahead_seconds": ahead,
        "ahead": written(ahead),
    }))
}

/// The Book's zone with its date and time. `time_zone` is null for a Book that never said.
pub fn read(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    now: Instant,
) -> Result<Value, StoreError> {
    let rows = stated(graph, scope)?;
    let mut answer = clock(&zone_of(&rows)?, now)?;
    if rows.is_empty() {
        answer["time_zone"] = Value::Null;
    }
    answer["database"] = json!(version());
    answer["stated"] = Value::Array(rows);
    Ok(answer)
}

/// Every zone there is, with its date and time now.
pub fn all(now: Instant) -> Result<Value, StoreError> {
    let zones = names()
        .into_iter()
        .filter(|name| name.contains('/'))
        .map(|name| clock(&TimeZone::find(name).map_err(no_day)?, now))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"database": version(), "time_zones": zones}))
}

/// From now on the Book keeps this clock.
pub fn change(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    now: Instant,
) -> Result<Value, StoreError> {
    let asked = text(payload, "time_zone");
    let zone = TimeZone::find(asked.trim()).map_err(|_| {
        refused("There is no such time zone. Write it like Africa/Harare or Europe/London.")
    })?;
    let rows = stated(graph, scope)?;
    let held = rows.last().map(|row| field(row, "time_zone"));
    if held != Some(zone.name()) {
        let row = json!({
            "id": vimbai_common::ids::service_id(),
            "position": rows.len(),
            "time_zone": zone.name(),
            "stated_at": now.to_string(),
            "stated_by": scope.user_id,
        });
        Records::new(graph, BOOK_TIME_ZONE).create(scope, &row)?;
    }
    read(graph, scope, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::temporal::read_moment;
    use vimbai_store::fake::MemoryGraph;

    fn at(text: &str) -> Instant {
        let moment = read_moment(text).expect("a moment");
        moment.instant().expect("a moment")
    }

    #[test]
    fn a_book_has_the_day_of_its_own_place() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let night = at("2026-12-31T23:30:00Z");
        let day = |scope: &BookScope| day_at(&graph, scope, night).expect("a day").to_string();
        assert_eq!(day(&scope), "2026-12-31");
        assert_eq!(
            read(&graph, &scope, night).expect("read")["time_zone"],
            Value::Null
        );

        let held = change(
            &graph,
            &scope,
            &json!({"time_zone": "africa/harare"}),
            night,
        );
        let held = held.expect("changed");
        assert_eq!(held["time_zone"], "Africa/Harare");
        assert_eq!(
            (held["time"].as_str(), held["ahead"].as_str()),
            (Some("01:30:00"), Some("+02:00"))
        );
        assert_eq!(day(&scope), "2027-01-01");
        assert_eq!(seconds_ahead(&graph, &scope, night), Ok(7_200));
        assert_eq!(day(&BookScope::new("user-1", "book-2")), "2026-12-31");
    }

    #[test]
    fn the_newest_zone_counts_and_the_older_ones_stay_on_record() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let now = at("2026-07-01T12:00:00Z");
        for zone in ["Africa/Harare", "Africa/Harare", "Europe/London"] {
            change(&graph, &scope, &json!({"time_zone": zone}), now).expect("changed");
        }
        let held = read(&graph, &scope, now).expect("read");
        assert_eq!(held["ahead"], "+01:00", "summer time");
        assert_eq!(held["stated"].as_array().map(Vec::len), Some(2));
        let wrong = change(&graph, &scope, &json!({"time_zone": "Harare"}), now);
        assert!(matches!(wrong, Err(StoreError::Invalid(_))), "{wrong:?}");
    }

    #[test]
    fn every_zone_is_offered_with_its_time() {
        let all = all(at("2026-07-01T12:00:00Z")).expect("zones");
        let zones = all["time_zones"].as_array().expect("a list");
        assert!(zones.len() > 540, "{}", zones.len());
        let nepal = zones
            .iter()
            .find(|one| one["time_zone"] == "Asia/Kathmandu");
        assert_eq!(nepal.expect("Nepal")["ahead"], "+05:45");
        assert_eq!(written(-12_600), "-03:30");
        assert_eq!(written(7_818), "+02:10:18");
    }
}

//! A day in the calendars people live by. The books keep the common calendar, and this only says how others call a day.

use serde_json::{json, Value};

use vimbai_calendar::civil::Weekday;
use vimbai_calendar::localisation::month_name;
use vimbai_calendar::systems::CalendarSystem;
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_store::read::{refused, text};
use vimbai_store::StoreError;

/// Every calendar with its months. A month of a leap year only is there too.
pub fn list() -> Value {
    let calendars = CalendarSystem::ALL.map(|one| {
        let (first, last) = one.years();
        let months = (1..=one.months()).map(|month| month_name(one, month, true));
        json!({
            "calendar": one.code(),
            "name": one.name(),
            "months": months.collect::<Vec<_>>(),
            "first_year": first,
            "last_year": last,
            "certainty": one.certainty().code(),
            "can_differ": one.certainty().can_differ(),
        })
    });
    json!({"calendars": calendars})
}

fn number<T: std::str::FromStr>(query: &Value, key: &str) -> Result<T, StoreError> {
    let given = text(query, key);
    let number = given.trim().parse();
    number.map_err(|_| refused(&format!("Say {key} as a whole number.")))
}

fn day_asked(query: &Value, today: &str) -> Result<CivilDate, StoreError> {
    let calendar = text(query, "calendar");
    if calendar.trim().is_empty() {
        let given = text(query, "date");
        let given = if given.trim().is_empty() {
            today
        } else {
            given.trim()
        };
        return read_date(given).map_err(|_| refused("Write the date like 2026-12-27."));
    }
    let system = CalendarSystem::find(calendar.trim())
        .ok_or_else(|| refused("There is no such calendar. /accounting/calendars names them."))?;
    let (year, month, day) = (
        number(query, "year")?,
        number(query, "month")?,
        number(query, "day")?,
    );
    let era = text(query, "era");
    let found = match era.trim() {
        "" => system.day(year, month, day),
        era => system.day_in_era(era, year, month, day),
    };
    found.ok_or_else(|| {
        let (first, last) = system.years();
        refused(&format!(
            "The calendar {} has no such day, or it is outside the years {first} to {last}.",
            system.name()
        ))
    })
}

/// One day in every calendar. A calendar that does not reach the day has null for it.
///
/// Asked with `date`, or with `calendar`, `year`, `month` and `day` of another calendar.
pub fn day(query: &Value, today: &str) -> Result<Value, StoreError> {
    let day = day_asked(query, today)?;
    let others = CalendarSystem::ALL.map(|system| {
        let date = system.date_on(day).ok();
        json!({
            "calendar": system.code(),
            "name": system.name(),
            "written": date.map(|one| one.to_string()),
            "era": date.and_then(|one| one.era),
            "year": date.map(|one| one.year),
            "month": date.map(|one| one.month),
            "month_name": date.map(|one| one.month_name()),
            "day": date.map(|one| one.day),
            "can_differ": system.certainty().can_differ(),
        })
    });
    Ok(json!({
        "date": day.to_string(),
        "weekday": Weekday::of(day).name(),
        "calendars": others,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(query: Value) -> Result<Value, StoreError> {
        day(&query, "2026-12-27")
    }

    #[test]
    fn a_day_is_shown_in_every_calendar() {
        let today = asked(json!({})).expect("a day");
        assert_eq!(
            (today["date"].as_str(), today["weekday"].as_str()),
            (Some("2026-12-27"), Some("Sunday"))
        );
        let of = |answer: &Value, code: &str| {
            let rows = answer["calendars"].as_array().expect("a list").iter();
            rows.clone()
                .find(|row| row["calendar"] == code)
                .expect("a calendar")["written"]
                .clone()
        };
        assert_eq!(of(&today, "ethiopian"), "18 Tahsas 2019");
        assert_eq!(of(&today, "japanese"), "27 December Reiwa 8");
        // the published Saudi calendar is known until May 2029
        let later = asked(json!({"date": "2030-01-01"})).expect("a day");
        assert_eq!(of(&later, "umm_al_qura"), Value::Null);
        assert_eq!(of(&later, "islamic"), "25 Shaban 1451");
    }

    #[test]
    fn a_day_of_another_calendar_is_found() {
        let found = |query| asked(query).map(|answer| answer["date"].clone());
        let new_year = json!({"calendar": "ethiopian", "year": "2020", "month": "1", "day": "1"});
        assert_eq!(found(new_year), Ok(json!("2027-09-12")));
        let era =
            json!({"calendar": "japanese", "era": "Heisei", "year": "1", "month": "1", "day": "8"});
        assert_eq!(found(era), Ok(json!("1989-01-08")));
        for wrong in [
            json!({"date": "2026-02-30"}),
            json!({"calendar": "mayan", "year": "1", "month": "1", "day": "1"}),
            json!({"calendar": "hebrew", "year": "5788", "month": "6", "day": "1"}),
            json!({"calendar": "hebrew", "year": "5788", "month": "6"}),
        ] {
            assert!(
                matches!(found(wrong.clone()), Err(StoreError::Invalid(_))),
                "{wrong}"
            );
        }
    }

    #[test]
    fn every_calendar_is_listed_with_its_months() {
        let all = list();
        let calendars = all["calendars"].as_array().expect("a list");
        assert_eq!(calendars.len(), 10);
        assert!(calendars.iter().all(|one| one["months"]
            .as_array()
            .is_some_and(|months| months.len() >= 12)));
    }
}

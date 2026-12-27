//! The financial years of a Book: which one a day is in, and changing when they start.

use serde_json::{json, Value};

use super::periods_of;
use vimbai_books::configuration::financial_year::{
    changes, financial_years, proposed_change, record_change, said,
};
use vimbai_calendar::fiscal::{FiscalCalendar, FiscalYear, Length, Pattern};
use vimbai_common::dates::period_name;
use vimbai_common::temporal::{read_date, CivilDate, DatePeriod};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, YEAR_END_CLOSE};

/// The days of a year that was closed. A close from before 2026-12-27 kept only its year, and that was January to December.
pub(crate) fn closed_days(row: &Value) -> Result<DatePeriod, StoreError> {
    let year = field(row, "year");
    let day = |key: &str, otherwise: &str| {
        let kept = field(row, key);
        let written = if kept.is_empty() {
            format!("{year}-{otherwise}")
        } else {
            kept.to_owned()
        };
        read_date(&written)
            .map_err(|_| StoreError::Graph("a closed year of this Book cannot be read".into()))
    };
    DatePeriod::new(day("first_day", "01-01")?, day("last_day", "12-31")?)
        .map_err(|error| StoreError::Graph(error.to_string()))
}

fn year_shown(year: &FiscalYear, periods: &[(DatePeriod, bool)]) -> Result<Value, StoreError> {
    let quarters = year.quarters().map_err(said)?;
    let days = |days: &DatePeriod| json!({"first_day": days.first().to_string(), "last_day": days.last().to_string()});
    Ok(json!({
        "year": year.name(),
        "first_day": year.days().first().to_string(),
        "last_day": year.days().last().to_string(),
        "length": match year.length() {
            Length::Full => "full",
            Length::Short => "short",
            Length::Long => "long",
        },
        "periods": periods.iter().map(|(days, closed)| json!({
            "period": period_name(*days),
            "first_day": days.first().to_string(),
            "last_day": days.last().to_string(),
            "closed": closed,
        })).collect::<Vec<_>>(),
        "quarters": quarters.iter().map(days).collect::<Vec<_>>(),
    }))
}

fn shown(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    years: &FiscalCalendar,
    day: CivilDate,
) -> Result<Value, StoreError> {
    let year = years.year_on(day).map_err(said)?;
    let before = years.year_before(&year).map_err(said)?;
    let after = years.year_after(&year).map_err(said)?;
    let (first_month, first_day) = match years.pattern() {
        Pattern::Months(rule) => (json!(rule.month()), json!(rule.day())),
        Pattern::Weeks(_) => (Value::Null, Value::Null),
    };
    let periods = periods_of(graph, scope, &[&year, &before, &after])?;
    Ok(json!({
        "first_month": first_month,
        "day": first_day,
        "year": year_shown(&year, &periods[0])?,
        "year_before": year_shown(&before, &periods[1])?,
        "year_after": year_shown(&after, &periods[2])?,
        "changes": changes(graph, scope)?,
    }))
}

fn day_of(payload: &Value, today: &str) -> Result<CivilDate, StoreError> {
    let date = text(payload, "date");
    let date = if date.trim().is_empty() {
        today
    } else {
        date.trim()
    };
    read_date(date).map_err(|_| refused("The date has to be written like 2027-01-31."))
}

/// `GET /accounting/financial-year`: the financial year a `date` is in, or today without one, with the years beside it.
pub fn financial_year(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let years = financial_years(graph, scope)?;
    shown(graph, scope, &years, day_of(query, today)?)
}

/// `POST /accounting/financial-year`: start the years on another day. A year that was closed keeps its days.
pub fn change_financial_year(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let change = proposed_change(graph, scope, payload)?;
    for row in Records::new(graph, YEAR_END_CLOSE).every(scope)? {
        let closed = closed_days(&row)?;
        let now = change.years.year_on(closed.first()).map_err(said)?;
        if now.days() != closed {
            return Err(refused(&format!(
                "The year {} was closed with the days {} to {}, and this change would alter it. Say in starts from which day the years are to be different, after the years that are closed.",
                field(&row, "year"),
                closed.first(),
                closed.last()
            )));
        }
    }
    let years = record_change(graph, scope, change, today)?;
    shown(graph, scope, &years, day_of(&Value::Null, today)?)
}

/// The first day of the financial year a day is in.
pub(crate) fn first_day_of_year(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    day: &str,
) -> Result<Option<String>, StoreError> {
    let Ok(day) = read_date(day) else {
        return Ok(None);
    };
    let year = financial_years(graph, scope)?.year_on(day).map_err(said)?;
    Ok(Some(year.days().first().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    const TODAY: &str = "2026-12-27";

    #[test]
    fn the_year_of_a_day_is_told_with_its_months_and_quarters() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        let asked = json!({"first_month": 7});
        let now = change_financial_year(&graph, &scope, &asked, TODAY).expect("changed");
        assert_eq!(now["first_month"], json!(7));
        assert_eq!(now["year"]["year"], json!("2027"));
        assert_eq!(now["year"]["periods"][0]["period"], json!("2026-07"));
        assert_eq!(now["day"], json!(1));
        assert_eq!(now["year"]["quarters"][1]["first_day"], json!("2026-10-01"));
        assert_eq!(now["year_before"]["last_day"], json!("2026-06-30"));
        assert_eq!(now["changes"][0]["changed_at"], json!(TODAY));
        let earlier = json!({"date": "2026-06-30"});
        let earlier = financial_year(&graph, &scope, &earlier, TODAY).expect("a year");
        assert_eq!(earlier["year"], now["year_before"]);
        let wrong = json!({"date": "2026-06-31"});
        assert!(financial_year(&graph, &scope, &wrong, TODAY).is_err());
    }

    #[test]
    fn a_year_may_start_on_any_day_and_shows_what_is_closed() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        for month in ["2026-04", "2026-05"] {
            let close = json!({"period": month, "closes_on": "2026-06-01"});
            super::super::close_period(&graph, &scope, &close).expect("closed");
        }
        let asked = json!({"first_month": 4, "day": 6});
        let now = change_financial_year(&graph, &scope, &asked, TODAY).expect("changed");
        assert_eq!((&now["first_month"], &now["day"]), (&json!(4), &json!(6)));
        assert_eq!(now["year"]["first_day"], json!("2026-04-06"));
        assert_eq!(now["year"]["last_day"], json!("2027-04-05"));
        let first = &now["year"]["periods"][0];
        assert_eq!(first["period"], json!("2026-04-06/2026-05-05"));
        // April and May were closed as whole months, and that still counts
        assert_eq!(first["closed"], json!(true));
        assert_eq!(now["year"]["periods"][1]["closed"], json!(false));
    }

    #[test]
    fn a_closed_year_keeps_its_days() {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        // written before a close kept its days
        let row = json!({"year": "2026", "entry_date": "2027-01-01"});
        Records::new(&graph, YEAR_END_CLOSE)
            .create(&scope, &row)
            .expect("closed");
        let always = change_financial_year(&graph, &scope, &json!({"first_month": 7}), TODAY);
        assert!(always
            .expect_err("refused")
            .to_string()
            .contains("was closed"));
        let from = |starts: &str, between: &str| {
            let asked = json!({"first_month": 7, "starts": starts, "days_between": between});
            change_financial_year(&graph, &scope, &asked, TODAY)
        };
        assert!(from("2026-07", "short_year").is_err());
        assert!(from("2027-07", "join_year_before").is_err());
        assert!(from("2027-07", "short_year").is_ok());
    }
}

//! The financial years of a Book: which one a day is in, and changing when they start.

use serde_json::{json, Value};

use vimbai_books::configuration::financial_year::{
    changes, financial_years, proposed_change, record_change, said,
};
use vimbai_calendar::civil::months_of;
use vimbai_calendar::fiscal::{FiscalCalendar, FiscalYear, Length, Pattern};
use vimbai_common::temporal::{read_date, CivilDate, DatePeriod};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, YEAR_END_CLOSE};

/// The months of a year, as they are closed: `2026-07` to `2027-06`.
pub(crate) fn months(year: &FiscalYear) -> Result<Vec<String>, StoreError> {
    months_in(year.days())
}

/// The months that have a day in a period.
pub(crate) fn months_in(days: DatePeriod) -> Result<Vec<String>, StoreError> {
    let months = months_of(days).map_err(said)?;
    Ok(months.iter().map(ToString::to_string).collect())
}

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

fn year_shown(year: &FiscalYear) -> Result<Value, StoreError> {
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
        "months": months(year)?,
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
    let first_month = match years.pattern() {
        Pattern::Months(rule) => json!(rule.month()),
        Pattern::Weeks(_) => Value::Null,
    };
    Ok(json!({
        "first_month": first_month,
        "year": year_shown(&year)?,
        "year_before": year_shown(&before)?,
        "year_after": year_shown(&after)?,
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

/// `POST /accounting/financial-year`: start the years in another month. A year that was closed keeps its days.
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
                "The year {} was closed with the days {} to {}, and this change would alter it. Say in starts from which month the years are to be different, after the years that are closed.",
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
        assert_eq!(now["year"]["months"][0], json!("2026-07"));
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

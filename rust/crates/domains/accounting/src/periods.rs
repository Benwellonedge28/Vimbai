#![forbid(unsafe_code)]
//! Closed periods: the months a Book has reported on, and will not be written into again.
//!
//! A set of books is worth nothing the moment last month can change after somebody has read it. Reports are produced, a
//! bank statement is reconciled, a tax return is filed, and then a late invoice is typed with a date three weeks back and
//! every figure that was reported quietly becomes a different figure. Nothing looks broken; the numbers simply stop
//! matching what was sent.
//!
//! So a month can be closed. Closing is a decision recorded against the Book, not an edit to the journal: the entries
//! that are there stay exactly as they are, and what changes is that the posting check refuses anything dated inside a
//! closed month. A correction to a closed month is therefore an entry in the current month, which is what an accountant
//! does anyway, and reopening is a separate decision with its own record.
//!
//! A month is a whole one, `2026-11`, unless the Book's financial year starts on another day. A Book whose year starts on 15 July closes
//! from the 15th to the 14th, written `2026-07-15/2026-08-14`. The days are in the name, so a close keeps its days when the year is changed.
//!
//! Two rules are refused here rather than stored: a period that does not read as a month, and closing the same month
//! twice. A period later than the day of the close is refused too, because closing a month nobody has traded through yet
//! would block the very entries that belong in it.

pub mod adjustment_periods;
pub mod calendar;
pub mod close;
pub mod custom_period;
pub mod fiscal_year;
pub mod lifecycle;
pub mod other_calendars;
pub mod reopening;
pub mod restrictions;
pub mod status;
pub mod working_days;
pub mod year_end;

use serde_json::{json, Value};
use vimbai_books::configuration::financial_year::{financial_years, said};
use vimbai_calendar::fiscal::FiscalYear;
use vimbai_calendar::intervals::left_of;
use vimbai_common::dates::{period_days, period_name};
use vimbai_common::temporal::{read_date, DatePeriod};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{
    protected_period::PeriodOperation, BookScope, Graph, Records, StoreError, CLOSED_PERIOD,
};

pub use vimbai_common::dates::month_of;

/// A period as a person writes it: `2026-11`, and nothing else.
fn month_written_as_a_period(period: &str) -> Option<String> {
    let period = period.trim();
    if period.len() != 7 {
        return None;
    }
    month_of(&format!("{period}-01"))
}

/// A period as a person writes it, or nothing when it does not read as one.
///
/// A month is the unit everything here is stated in, so a caller that has been handed `2026-11` should not have to know how
/// the engine spells it.
pub fn period_of(period: &str) -> Option<String> {
    month_written_as_a_period(period)
}

/// The last day of a period, as the date its charge belongs to: `2026-11` reads as `2026-11-30`.
///
/// Depreciation is a charge for a month, and a month has no single day, so it is dated at the end of the month it belongs
/// to. That is also the date a reader expects to find it under in the journal.
pub fn last_day_of(period: &str) -> Option<String> {
    let period = period_of(period)?;
    let year: u32 = period[0..4].parse().ok()?;
    let month: u32 = period[5..7].parse().ok()?;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        // February has a day more in a leap year: a charge dated 29 February in a year without one would be a date that
        // does not exist
        _ if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) => {
            29
        }
        _ => 28,
    };
    Some(format!("{period}-{days:02}"))
}

/// The months this Book has closed, oldest first.
pub fn closed_months<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
) -> Result<Vec<String>, StoreError> {
    let rows = Records::new(graph, CLOSED_PERIOD).list(scope, 4000)?;
    Ok(active_months(&rows))
}

/// The days that are closed.
fn closed_spans(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Vec<DatePeriod>, StoreError> {
    closed_months(graph, scope)?
        .iter()
        .map(|period| {
            period_days(period).ok_or_else(|| {
                StoreError::Graph(format!("the closed period {period} cannot be read"))
            })
        })
        .collect()
}

/// The periods of a year, by name, and whether each is closed.
pub(crate) fn periods_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    years: &[&FiscalYear],
) -> Result<Vec<Vec<(DatePeriod, bool)>>, StoreError> {
    let closed = closed_spans(graph, scope)?;
    let with_state = |year: &&FiscalYear| {
        let periods = year.periods().iter();
        periods
            .map(|one| (one.days, left_of(one.days, &closed).is_empty()))
            .collect()
    };
    Ok(years.iter().map(with_state).collect())
}

/// The periods of a year that are open, by name.
pub(crate) fn open_in(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    year: &FiscalYear,
) -> Result<Vec<String>, StoreError> {
    let all = periods_of(graph, scope, &[year])?;
    let open = all.iter().flatten().filter(|(_, closed)| !closed);
    Ok(open.map(|(days, _)| period_name(*days)).collect())
}

/// The periods of a year that have been reopened on or after a day, whether or not they have been closed again since: the
/// record that a month moved after the year was closed stays true after the month is locked once more.
pub(crate) fn reopened_since(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    year: &FiscalYear,
    since: &str,
) -> Result<Vec<String>, StoreError> {
    let names: Vec<String> = year
        .periods()
        .iter()
        .map(|one| period_name(one.days))
        .collect();
    let rows = Records::new(graph, CLOSED_PERIOD).all_or_page(scope, 4000)?;
    let mut months: Vec<String> = rows
        .iter()
        .filter(|record| {
            let reopened = field(record, "reopened_on");
            !reopened.is_empty() && reopened >= since
        })
        .map(|record| field(record, "period").to_string())
        .filter(|period| names.contains(period))
        .collect();
    months.sort();
    months.dedup();
    Ok(months)
}

/// The last period of the Book that is over by the end of a month: the month itself, or from the 15th to the 14th.
pub fn period_ending_by(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    month: &str,
) -> Result<DatePeriod, StoreError> {
    let days = period_days(month).ok_or_else(not_a_period)?;
    let years = financial_years(graph, scope)?;
    let (_, inside) = years.period_on(days.last()).map_err(said)?;
    if inside.days.last() == days.last() {
        return Ok(inside.days);
    }
    let before = inside.days.first().plus_days(-1);
    let before = before.map_err(|error| said(error.into()))?;
    let (_, before) = years.period_on(before).map_err(said)?;
    Ok(before.days)
}

/// A close has to be of a period the Book has. Closing July when its months run from the 15th would lock days of the next year.
pub fn require_own_period(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    fields: &Value,
) -> Result<(), StoreError> {
    let period = field(fields, "period");
    let days = period_days(period).ok_or_else(not_a_period)?;
    let years = financial_years(graph, scope)?;
    let (_, own) = years.period_on(days.first()).map_err(said)?;
    if own.days == days {
        return Ok(());
    }
    let (_, last) = years.period_on(days.last()).map_err(said)?;
    let mut names = vec![period_name(own.days), period_name(last.days)];
    names.dedup();
    Err(refused(&format!(
        "{period} is not a period of this Book, because of the day its financial year starts. Close {} instead.",
        names.join(" or ")
    )))
}

fn not_a_period() -> StoreError {
    refused(
        "A period reads as a month: write it like 2026-11, the year and then the month. A Book whose year starts on another day writes both days, like 2026-07-15/2026-08-14.",
    )
}

fn active_months(rows: &[Value]) -> Vec<String> {
    let mut months: Vec<String> = rows
        .iter()
        // a month that has been reopened is open again: the close record stays as the record of both acts, and the
        // reopening it carries is what says the month is no longer locked
        .filter(|record| field(record, "reopened_on").is_empty())
        .map(|record| field(record, "period").to_string())
        .filter(|period| !period.is_empty())
        .collect();
    months.sort();
    months.dedup();
    months
}

/// `POST /accounting/closed-periods/`: lock a month.
///
/// The day of the close is supplied by the caller rather than read from a clock, so the same request means the same
/// thing tomorrow and a test can pin it.
pub fn close_period<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let mut fields = prepare_close(payload)?;
    require_own_period(graph, scope, &fields)?;
    let month = field(&fields, "period").to_string();
    let rows = Records::new(graph, CLOSED_PERIOD).all_or_page(scope, 4000)?;
    let history = History::of(&rows, &month);
    match history.active.len() {
        0 => {}
        1 => {
            return Err(refused(&format!(
                "{month} is already closed, so nothing more can be posted into it."
            )))
        }
        _ => return Err(conflicting_history()),
    }
    // closing again after a reopening starts a new close; the old record keeps its reopening and its reason
    if let Some(latest) = history.latest_reopening() {
        if field(&fields, "closes_on") < field(latest, "reopened_on") {
            return Err(refused(
                "Choose a close date on or after the date this month was reopened.",
            ));
        }
    }
    fields["closed_by"] = json!(text(payload, "closed_by"));
    fields["close_history_seen"] = json!(history.all);
    Records::new(graph, CLOSED_PERIOD).create(scope, &fields)
}

/// Every close record of one month in a Book: those still locking it, and those a reopening unlocked.
struct History<'a> {
    active: Vec<&'a Value>,
    reopened: Vec<&'a Value>,
    all: usize,
}

impl<'a> History<'a> {
    fn of(rows: &'a [Value], month: &str) -> Self {
        let of_month: Vec<&Value> = rows
            .iter()
            .filter(|record| field(record, "period") == month)
            .collect();
        let (reopened, active) = of_month
            .iter()
            .partition(|record| !field(record, "reopened_on").is_empty());
        History {
            active,
            reopened,
            all: of_month.len(),
        }
    }

    /// The last reopening, by its day and then its record id, so the same history always names the same one.
    fn latest_reopening(&self) -> Option<&'a Value> {
        self.reopened.iter().copied().max_by(|one, two| {
            field(one, "reopened_on")
                .cmp(field(two, "reopened_on"))
                .then_with(|| field(one, "id").cmp(field(two, "id")))
        })
    }
}

fn conflicting_history() -> StoreError {
    refused(
        "This month has conflicting close records. Ask a Book administrator to review its close history.",
    )
}

/// What the automatic close did with a month.
#[derive(Debug, Clone, PartialEq)]
pub enum AutomaticClose {
    /// The month was open and had never been closed, and is closed now.
    Closed(Value),
    /// The month was already closed; the day it was closed on, from its record.
    AlreadyClosed { closes_on: String },
    /// A person reopened the month, so it is left open: the reopening that says why.
    HeldOpen {
        reopened_on: String,
        reason: String,
        record_id: String,
    },
}

/// The clock's close of a month, for automation only: no request field can choose it.
///
/// It never undoes a person's decision. A month somebody reopened stays open, however often the clock asks, and a close
/// decided before a reopening landed is refused by the store and decided again from the history as it now is.
pub fn close_automatically<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    period: &str,
    closes_on: &str,
) -> Result<AutomaticClose, StoreError> {
    let payload = json!({"period": period, "closes_on": closes_on, "closed_by": "automation"});
    for _ in 0..3 {
        let mut fields = prepare_close(&payload)?;
        require_own_period(graph, scope, &fields)?;
        let month = field(&fields, "period").to_string();
        let rows = Records::new(graph, CLOSED_PERIOD).all_or_page(scope, 4000)?;
        let history = History::of(&rows, &month);
        match history.active.len() {
            0 => {}
            1 => {
                return Ok(AutomaticClose::AlreadyClosed {
                    closes_on: field(history.active[0], "closes_on").to_string(),
                })
            }
            _ => return Err(conflicting_history()),
        }
        if let Some(latest) = history.latest_reopening() {
            return Ok(AutomaticClose::HeldOpen {
                reopened_on: field(latest, "reopened_on").to_string(),
                reason: field(latest, "reopen_reason").to_string(),
                record_id: field(latest, "id").to_string(),
            });
        }
        fields["closed_by"] = json!("automation");
        fields["close_history_seen"] = json!(history.all);
        match Records::new(graph, CLOSED_PERIOD).create(scope, &fields) {
            Ok(record) => return Ok(AutomaticClose::Closed(record)),
            // the history moved while this was decided: read it again rather than lock over a person's decision
            Err(StoreError::Conflict(_)) => continue,
            Err(other) => return Err(other),
        }
    }
    Err(StoreError::Conflict(format!(
        "The close history of {period} kept changing, so the clock left it as it is."
    )))
}

fn prepare_close(payload: &Value) -> Result<Value, StoreError> {
    let period = text(payload, "period");
    // a period is written as a month, so it is read as one: appending a day would turn the year "2026" into January,
    // which is exactly the sort of half-right answer this check exists to stop
    let month = period.trim();
    let days = period_days(month).ok_or_else(not_a_period)?;
    let closes_on = text(payload, "closes_on");
    if month_of(&closes_on).is_none() {
        return Err(refused(
            "Say the day the month is being closed: closes_on, like 2026-11-18.",
        ));
    }
    if closes_on.trim() < days.first().to_string().as_str() {
        return Err(refused(&format!(
            "{month} has not started yet, so it cannot be closed. It can be closed once it is over."
        )));
    }
    Ok(json!({"period": month, "closes_on": closes_on, "note": text(payload, "note")}))
}

/// `GET /accounting/closed-periods/`: the months closed, and where the open books begin.
///
/// `open_from` is the first day after the most recent closed month, which is the date a person needs when they are
/// about to write an entry and want to know the earliest day it can carry.
pub fn list_periods<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {
    let rows = Records::new(graph, CLOSED_PERIOD).list(scope, 4000)?;
    Ok(period_listing(&rows, true))
}

/// Build the existing period response from a consistent protected snapshot.
pub fn protected_period_listing(rows: &[Value]) -> Value {
    period_listing(rows, false)
}

fn period_listing(rows: &[Value], include_actor_and_notes: bool) -> Value {
    let months = active_months(rows);
    let closed: Vec<Value> = rows
        .iter()
        .filter(|record| !field(record, "period").is_empty())
        .map(|record| {
            let mut projected = json!({
                "period": field(record, "period"),
                "closes_on": field(record, "closes_on"),
                "reopened_on": field(record, "reopened_on"),
            });
            if include_actor_and_notes {
                for key in ["closed_by", "note", "reopen_reason"] {
                    projected[key] = json!(field(record, key));
                }
            }
            projected
        })
        .collect();
    // a month locked by more than one close is a history that needs a person to review it before it can change again
    let mut conflicting: Vec<Value> = Vec::new();
    for month in &months {
        let active: Vec<&str> = rows
            .iter()
            .filter(|record| {
                field(record, "period") == month && field(record, "reopened_on").is_empty()
            })
            .map(|record| field(record, "id"))
            .collect();
        if active.len() > 1 {
            conflicting.push(json!({"period": month, "record_ids": active}));
        }
    }
    let mut listing = json!({
        "closed": closed,
        "closed_months": months,
        "open_from": open_from(&months),
    });
    if !conflicting.is_empty() {
        listing["conflicting"] = json!(conflicting);
    }
    listing
}

/// `POST /accounting/closed-periods/reopen`: unlock a month that was closed by mistake.
///
/// A close is a decision, and so is reopening one: the day and the reason are supplied by the caller, and both are kept
/// on the close record rather than a second record being written. That way one record says the month was locked, on what
/// day, by whom, and then unlocked, on what day, by whom and why - and a month with a reopening on it is open again,
/// because `closed_months` no longer counts it.
///
/// Nothing about the entries already posted changes. Reopening does not rewrite a figure; it only says the month may be
/// posted into again, which is what a late bill needs.
pub fn reopen_period<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let fields = prepare_reopen(payload)?;
    let month = field(&fields, "period");
    let reopened_on = field(&fields, "reopened_on");
    let records = Records::new(graph, CLOSED_PERIOD).all_or_page(scope, 4000)?;
    let history = History::of(&records, month);
    let record = match history.active.len() {
        1 => history.active[0],
        0 if history.all == 0 => {
            return Err(refused(&format!(
                "{month} has no active close to reopen. Only a month that has been closed can be reopened."
            )))
        }
        0 => return Err(refused(&format!("{month} is already open."))),
        _ => return Err(conflicting_history()),
    };
    if field(record, "closes_on") > reopened_on {
        return Err(refused(&format!(
            "{month} was closed on {}, so it cannot be reopened on {reopened_on}, a day before that. Reopen it on \
             the day it was closed or later.",
            field(record, "closes_on")
        )));
    }
    let patch = json!({
        "reopened_on": reopened_on, "reopen_reason": fields["reopen_reason"],
        "reopened_by": text(payload, "reopened_by"),
    });
    Records::new(graph, CLOSED_PERIOD).update(scope, field(record, "id"), &patch)
}

fn prepare_reopen(payload: &Value) -> Result<Value, StoreError> {
    let period = text(payload, "period");
    let month = period.trim();
    period_days(month).ok_or_else(not_a_period)?;
    let reopened_on = text(payload, "reopened_on");
    // the day is read as a date, and then compared as one: the month it falls in is not what the close is compared to
    let Some(_) = month_of(&reopened_on) else {
        return Err(refused(
            "Say the day the month is being reopened: reopened_on, like 2026-11-20.",
        ));
    };
    let reason = text(payload, "reason");
    if reason.trim().is_empty() {
        return Err(refused(&format!(
            "Say why {month} is being reopened. A month is reopened because something belongs in it, and the reason is \
             kept with the close so the books can be read later."
        )));
    }
    Ok(json!({"period": month, "reopened_on": reopened_on, "reopen_reason": reason}))
}

/// Derive the exact authorised financial command using the established period validation.
pub fn prepare_protected_change(
    operation: PeriodOperation,
    payload: &Value,
) -> Result<Value, StoreError> {
    if !payload.is_object() {
        return Err(refused("a period change must be an object"));
    }
    match operation {
        PeriodOperation::Close => prepare_close(payload),
        PeriodOperation::Reopen => prepare_reopen(payload),
    }
}

/// The day after the last closed one.
fn open_from(closed: &[String]) -> Option<String> {
    let last = closed
        .iter()
        .filter_map(|period| Some(period_days(period)?.last()));
    Some(last.max()?.plus_days(1).ok()?.to_string())
}

/// The first day of the month after `2026-11`, as a date: `2026-12-01`.
pub fn first_day_after(month: &str) -> String {
    let year: i32 = month[..4].parse().unwrap_or(0);
    let number: u32 = month[5..7].parse().unwrap_or(1);
    if number == 12 {
        format!("{:04}-01-01", year + 1)
    } else {
        format!("{:04}-{:02}-01", year, number + 1)
    }
}

/// Whether a date falls in a month this Book has closed, and the sentence to answer with when it does.
///
/// Read by the posting path before anything is written, so an entry into a closed month is refused rather than stored
/// and noticed later.
pub fn refusal_for<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry_date: &str,
) -> Result<Option<String>, StoreError> {
    Ok(closed_on(graph, scope, entry_date)?.map(|period| {
        format!(
            "{period} is closed, so nothing can be posted into it. Date the entry in an open month, or reopen {period} \
             if it was closed by mistake."
        )
    }))
}

/// The closed period a day is in, if any.
pub fn closed_on(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    date: &str,
) -> Result<Option<String>, StoreError> {
    let day = read_date(vimbai_common::dates::day_part(date)).ok();
    let month = month_of(date);
    let inside = |period: &String| match day {
        Some(day) => period_days(period).is_some_and(|days| days.contains(day)),
        None => month.as_ref() == Some(period),
    };
    Ok(closed_months(graph, scope)?.into_iter().find(inside))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn close(graph: &MemoryGraph, period: &str, closes_on: &str) -> Result<Value, StoreError> {
        close_period(
            graph,
            &scope(),
            &json!({"period": period, "closes_on": closes_on, "closed_by": "Samuel"}),
        )
    }

    fn reopen(
        graph: &MemoryGraph,
        period: &str,
        reopened_on: &str,
        reason: &str,
    ) -> Result<Value, StoreError> {
        reopen_period(
            graph,
            &scope(),
            &json!({
                "period": period,
                "reopened_on": reopened_on,
                "reopened_by": "Samuel",
                "reason": reason,
            }),
        )
    }

    #[test]
    fn automatic_close_after_reopening_leaves_the_month_open() {
        let graph = MemoryGraph::new();
        let first = close_automatically(&graph, &scope(), "2026-11", "2026-12-01").expect("closed");
        assert!(matches!(first, AutomaticClose::Closed(_)), "{first:?}");
        let again = close_automatically(&graph, &scope(), "2026-11", "2026-12-02").expect("again");
        assert_eq!(
            again,
            AutomaticClose::AlreadyClosed {
                closes_on: "2026-12-01".into()
            }
        );

        reopen(
            &graph,
            "2026-11",
            "2026-12-05",
            "the supplier's bill came late",
        )
        .expect("reopened");
        let later = close_automatically(&graph, &scope(), "2026-11", "2026-12-06").expect("later");
        match later {
            AutomaticClose::HeldOpen {
                reopened_on,
                reason,
                ..
            } => {
                assert_eq!(reopened_on, "2026-12-05");
                assert_eq!(reason, "the supplier's bill came late");
            }
            other => panic!("the reopened month was closed again: {other:?}"),
        }
        assert!(closed_months(&graph, &scope()).unwrap().is_empty());
        let rows = Records::new(&graph, CLOSED_PERIOD)
            .list(&scope(), 100)
            .unwrap();
        assert_eq!(
            rows.len(),
            1,
            "one close, with its reopening kept: {rows:?}"
        );
    }

    #[test]
    fn explicit_reclose_preserves_the_prior_reopening() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-11", "2026-12-01").expect("closed");
        reopen(&graph, "2026-11", "2026-12-05", "a late bill").expect("reopened");
        let early = close(&graph, "2026-11", "2026-12-04").expect_err("before the reopening");
        assert!(
            early
                .to_string()
                .contains("on or after the date this month was reopened"),
            "{early}"
        );
        close(&graph, "2026-11", "2026-12-07").expect("closed again");

        let rows = Records::new(&graph, CLOSED_PERIOD)
            .list(&scope(), 100)
            .unwrap();
        assert_eq!(rows.len(), 2, "{rows:?}");
        let old = rows
            .iter()
            .find(|row| field(row, "closes_on") == "2026-12-01")
            .unwrap();
        assert_eq!(field(old, "reopen_reason"), "a late bill");
        assert_eq!(closed_months(&graph, &scope()).unwrap(), ["2026-11"]);
        // the month is locked, and only the month: December is still open
        assert!(refusal_for(&graph, &scope(), "2026-11-20")
            .unwrap()
            .is_some());
        assert!(refusal_for(&graph, &scope(), "2026-12-03")
            .unwrap()
            .is_none());

        let twice = reopen(&graph, "2026-11", "2026-12-08", "another").expect("reopened again");
        assert_eq!(field(&twice, "closes_on"), "2026-12-07");
        let open = reopen(&graph, "2026-11", "2026-12-09", "and again").expect_err("already open");
        assert!(open.to_string().contains("already open"), "{open}");
    }

    #[test]
    fn a_date_reads_as_the_month_it_falls_in() {
        assert_eq!(month_of("2026-11-18").as_deref(), Some("2026-11"));
        assert_eq!(month_of("2026-01-01").as_deref(), Some("2026-01"));
        // anything that is not a date is not a month, so it can neither match nor pass by pretending
        assert_eq!(month_of(""), None);
        assert_eq!(month_of("2026"), None);
        assert_eq!(month_of("2026-13-01"), None);
        assert_eq!(month_of("november"), None);
    }

    #[test]
    fn closing_a_month_is_remembered_and_the_open_books_begin_the_day_after() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-10", "2026-11-05").expect("October closes");
        close(&graph, "2026-11", "2026-12-02").expect("November closes");

        let answer = list_periods(&graph, &scope()).expect("the periods");
        assert_eq!(
            answer["closed_months"],
            json!(["2026-10", "2026-11"]),
            "the months come back in order, so the most recent one is the last"
        );
        assert_eq!(answer["open_from"], json!("2026-12-01"));
        assert_eq!(answer["closed"][1]["closed_by"], json!("Samuel"));
    }

    #[test]
    fn the_year_turns_over_without_reading_as_december_of_the_same_year() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-12", "2027-01-04").expect("December closes");
        let answer = list_periods(&graph, &scope()).expect("the periods");
        assert_eq!(answer["open_from"], json!("2027-01-01"));
    }

    #[test]
    fn closing_the_same_month_twice_is_refused_rather_than_recorded_twice() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-11", "2026-12-01").expect("November closes");
        let again = close(&graph, "2026-11", "2026-12-02").expect_err("and cannot close twice");
        let words = again.to_string();
        assert!(words.contains("2026-11 is already closed"), "{words}");
        // and the Book still holds one decision about it, not two
        assert_eq!(
            list_periods(&graph, &scope()).expect("periods")["closed_months"],
            json!(["2026-11"])
        );
    }

    #[test]
    fn a_month_that_has_not_started_cannot_be_closed() {
        let graph = MemoryGraph::new();
        let refused = close(&graph, "2026-12", "2026-11-18").expect_err("December has not begun");
        let words = refused.to_string();
        assert!(words.contains("has not started yet"), "{words}");
        assert!(
            list_periods(&graph, &scope()).expect("periods")["closed_months"]
                .as_array()
                .expect("months")
                .is_empty()
        );
    }

    #[test]
    fn a_period_that_is_not_a_month_is_refused_with_the_shape_to_write() {
        let graph = MemoryGraph::new();
        for wrong in ["2026", "november", "2026-13", "26-11"] {
            let refused = close(&graph, wrong, "2026-11-18").expect_err("not a month");
            assert!(
                refused.to_string().contains("write it like 2026-11"),
                "{wrong} answered {refused}"
            );
        }
    }

    #[test]
    fn a_close_without_a_day_is_refused() {
        let graph = MemoryGraph::new();
        let refused = close_period(&graph, &scope(), &json!({"period": "2026-11"}))
            .expect_err("no day of close");
        assert!(refused.to_string().contains("closes_on"), "{refused}");
    }

    #[test]
    fn an_entry_dated_in_a_closed_month_is_refused_and_the_sentence_names_the_way_out() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-11", "2026-12-01").expect("November closes");

        let words = refusal_for(&graph, &scope(), "2026-11-30")
            .expect("the check")
            .expect("a refusal");
        assert!(words.contains("2026-11 is closed"), "{words}");
        assert!(words.contains("reopen 2026-11"), "{words}");

        // the same day in an open month passes, and a neighbouring month is untouched
        assert_eq!(
            refusal_for(&graph, &scope(), "2026-12-01").expect("check"),
            None
        );
        assert_eq!(
            refusal_for(&graph, &scope(), "2026-10-31").expect("check"),
            None
        );
    }

    #[test]
    fn nothing_is_closed_until_something_is_closed() {
        let graph = MemoryGraph::new();
        let answer = list_periods(&graph, &scope()).expect("periods");
        assert_eq!(answer["closed_months"], json!([]));
        assert_eq!(answer["open_from"], Value::Null);
        assert_eq!(
            refusal_for(&graph, &scope(), "2026-11-18").expect("check"),
            None
        );
    }

    #[test]
    fn a_closed_month_can_be_reopened_and_then_a_late_entry_belongs_in_it() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-11", "2026-12-01").expect("November closes");
        assert!(refusal_for(&graph, &scope(), "2026-11-30")
            .expect("check")
            .is_some());

        let answered =
            reopen(&graph, "2026-11", "2026-12-02", "a bill arrived late").expect("reopened");
        assert_eq!(answered["reopened_on"], json!("2026-12-02"));
        assert_eq!(answered["reopen_reason"], json!("a bill arrived late"));

        // the month is open again, so the late entry is no longer refused
        assert_eq!(
            refusal_for(&graph, &scope(), "2026-11-30").expect("check"),
            None
        );
        // and the close record still says the month was locked, and then unlocked, with the reason kept
        let periods = list_periods(&graph, &scope()).expect("periods");
        assert_eq!(periods["closed_months"], json!([]));
        assert_eq!(periods["closed"][0]["closes_on"], json!("2026-12-01"));
        assert_eq!(periods["closed"][0]["reopened_on"], json!("2026-12-02"));
        assert_eq!(
            periods["closed"][0]["reopen_reason"],
            json!("a bill arrived late")
        );
        // and it can be closed again, because the reopening did not delete the history
        close(&graph, "2026-11", "2026-12-03").expect("closed again");
        assert!(refusal_for(&graph, &scope(), "2026-11-30")
            .expect("check")
            .is_some());
    }

    #[test]
    fn reopening_says_what_it_needs_and_refuses_a_month_that_was_never_closed() {
        let graph = MemoryGraph::new();
        let never = reopen(&graph, "2026-11", "2026-12-02", "a bill arrived late")
            .expect_err("nothing to reopen");
        assert!(
            never.to_string().contains("no active close to reopen"),
            "{never}"
        );

        close(&graph, "2026-11", "2026-12-01").expect("November closes");
        let no_day = reopen(&graph, "2026-11", "", "a bill arrived late").expect_err("no day");
        assert!(no_day.to_string().contains("reopened_on"), "{no_day}");

        let no_reason = reopen(&graph, "2026-11", "2026-12-02", "  ").expect_err("no reason");
        assert!(
            no_reason
                .to_string()
                .contains("Say why 2026-11 is being reopened"),
            "{no_reason}"
        );

        let before_the_close =
            reopen(&graph, "2026-11", "2026-11-30", "a bill arrived late").expect_err("too early");
        assert!(
            before_the_close.to_string().contains("a day before that"),
            "{before_the_close}"
        );

        let not_a_month = reopen(&graph, "2026", "2026-12-02", "a bill").expect_err("not a month");
        assert!(
            not_a_month.to_string().contains("write it like 2026-11"),
            "{not_a_month}"
        );

        // nothing above reopened the month: a refusal changes nothing
        assert!(refusal_for(&graph, &scope(), "2026-11-30")
            .expect("check")
            .is_some());
    }

    #[test]
    fn reopening_the_same_month_twice_is_refused_the_second_time() {
        let graph = MemoryGraph::new();
        close(&graph, "2026-11", "2026-12-01").expect("November closes");
        reopen(&graph, "2026-11", "2026-12-02", "a bill arrived late").expect("reopened");
        let twice = reopen(&graph, "2026-11", "2026-12-03", "again").expect_err("already open");
        assert!(twice.to_string().contains("already open"), "{twice}");
    }

    #[test]
    fn a_book_whose_year_starts_on_the_15th_closes_from_the_15th_to_the_14th() {
        let graph = MemoryGraph::new();
        let asked = json!({"first_month": 7, "day": 15});
        fiscal_year::change_financial_year(&graph, &scope(), &asked, "2026-12-27").expect("set");
        let month = close(&graph, "2026-07", "2026-08-20").expect_err("not its period");
        assert!(
            month
                .to_string()
                .contains("Close 2026-06-15/2026-07-14 or 2026-07-15/2026-08-14 instead"),
            "{month}"
        );
        close(&graph, "2026-07-15/2026-08-14", "2026-08-20").expect("closed");
        let closed = |day: &str| refusal_for(&graph, &scope(), day).expect("check").is_some();
        assert!(closed("2026-07-15") && closed("2026-08-14T10:00:00"));
        assert!(!closed("2026-07-14") && !closed("2026-08-15"));
        let listed = list_periods(&graph, &scope()).expect("periods");
        assert_eq!(listed["closed_months"], json!(["2026-07-15/2026-08-14"]));
        assert_eq!(listed["open_from"], json!("2026-08-15"));
        assert!(close(&graph, "2026-07-15/2026-08-14", "2026-08-20").is_err());
        reopen(&graph, "2026-07-15/2026-08-14", "2026-08-21", "a late bill").expect("reopened");
        assert!(!closed("2026-07-15"));
        let ending = |month| period_ending_by(&graph, &scope(), month).map(period_name);
        assert_eq!(
            ending("2026-08").expect("a period"),
            "2026-07-15/2026-08-14"
        );
    }
}

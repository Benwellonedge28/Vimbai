//! Entries that come back by themselves, such as the rent of every month.
//!
//! A person writes one down once. From then on each is posted on its day, by the clock or by a press of a button, and never twice: its
//! reference says which one it is, and the journal refuses the same reference a second time.
//!
//! What cannot be posted is not lost and not guessed. It stays waiting, with the reason, until it can be, or until a person leaves it out.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use serde_json::{json, Value};

use vimbai_books::configuration::revisions::CurrencyHistory;
use vimbai_books::configuration::working_days::{said, working_days};
use vimbai_calendar::arithmetic::MonthEnd;
use vimbai_calendar::business_days::{BusinessCalendar, WorkingWeek};
use vimbai_calendar::civil::Weekday;
use vimbai_calendar::conventions::business_day::Convention;
use vimbai_calendar::recurrence::{Ends, Every, Recurrence};
use vimbai_common::temporal::{days_in_month, read_date, CivilDate, DatePeriod};
use vimbai_store::read::{field, or_default, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, REPEATING_ENTRY};

use crate::ledger_book::{create_entry, recorded, validated_for_book};

/// The source every entry made here carries.
pub const SOURCE: &str = "RepeatingEntries";

/// A day of rest can put a posting off, or bring it forward, by less than this.
const MOVED_AT_MOST: i64 = 366;

/// At most so many are posted at once. The rest follow the next time.
const AT_ONCE: usize = 500;

/// One time an entry comes back.
#[derive(Clone, Copy)]
struct Due {
    /// The day the rule gives, which names it for ever.
    day: CivilDate,
    /// The day it is posted on.
    posts_on: CivilDate,
}

struct Repeating<'a> {
    row: &'a Value,
    rule: Recurrence,
    convention: Convention,
}

fn day_of(row: &Value, key: &str) -> Result<CivilDate, StoreError> {
    read_date(field(row, key).trim()).map_err(|_| refused(&format!("Write {key} like 2027-01-31.")))
}

/// A whole number above nothing, or `None` when it was not given.
fn number<T: TryFrom<u64>>(row: &Value, key: &str) -> Result<Option<T>, StoreError> {
    let number = match &row[key] {
        Value::Null => return Ok(None),
        Value::String(text) if text.trim().is_empty() => return Ok(None),
        Value::String(text) => text.trim().parse::<u64>().ok(),
        other => other.as_u64(),
    };
    let number = number.filter(|one| *one > 0);
    match number.and_then(|one| T::try_from(one).ok()) {
        Some(number) => Ok(Some(number)),
        None => Err(refused(&format!(
            "{key} has to be a whole number above 0, and not a very large one."
        ))),
    }
}

impl<'a> Repeating<'a> {
    fn read(row: &'a Value) -> Result<Self, StoreError> {
        let first = day_of(row, "first_date")?;
        let each = number(row, "every")?.unwrap_or(NonZeroU16::MIN.get());
        let each = NonZeroU16::new(each).unwrap_or(NonZeroU16::MIN);
        let month_end = if row["last_day_of_month"] == json!(true) {
            if days_in_month(first.year(), first.month()) != Ok(first.day()) {
                return Err(refused(
                    "For the last day of every month, the first date has to be the last day of its month.",
                ));
            }
            MonthEnd::Keep
        } else {
            MonthEnd::Last
        };
        let months = |count: u16| {
            each.checked_mul(NonZeroU16::new(count).unwrap_or(NonZeroU16::MIN))
                .map(|months| Every::Months(months, month_end))
                .ok_or_else(|| refused("every is a very large number."))
        };
        let every = match field(row, "unit") {
            "day" => Every::Days(each),
            "week" => Every::Weeks(each, WorkingWeek::new(&[Weekday::of(first)]).map_err(said)?),
            "month" => months(1)?,
            "year" => months(12)?,
            _ => return Err(refused("unit has to be day, week, month or year.")),
        };
        let times = number(row, "times")?;
        let ends = match (field(row, "last_date").trim(), times) {
            ("", None) => Ends::Never,
            ("", Some(times)) => Ends::After(times),
            (_, None) => {
                let last = day_of(row, "last_date")?;
                if last < first {
                    return Err(refused("last_date comes before first_date."));
                }
                Ends::On(last)
            }
            (_, Some(_)) => return Err(refused("Say last_date or times, and not both.")),
        };
        let convention = match field(row, "closed_day") {
            "" | "keep" => Convention::Unadjusted,
            "next" => Convention::ModifiedFollowing,
            "previous" => Convention::ModifiedPreceding,
            _ => return Err(refused("closed_day has to be keep, next or previous.")),
        };
        let mut rule = Recurrence::new(first, every, ends).map_err(said)?;
        for day in field(row, "skipped")
            .split(',')
            .filter(|day| !day.is_empty())
        {
            let day = read_date(day)
                .map_err(|_| StoreError::Graph("a repeating entry cannot be read".into()))?;
            rule.leave_out(day);
        }
        Ok(Self {
            row,
            rule,
            convention,
        })
    }

    fn moved(
        &self,
        day: CivilDate,
        calendar: Option<&BusinessCalendar>,
    ) -> Result<Due, StoreError> {
        let posts_on = match (self.convention, calendar) {
            (Convention::Unadjusted, _) => day,
            (convention, Some(calendar)) => convention.adjust(day, calendar).map_err(said)?,
            (_, None) => {
                return Err(refused(
                    "Say first which days the business works, under working days and holidays. Without them nobody knows which day is closed.",
                ))
            }
        };
        Ok(Due { day, posts_on })
    }

    /// Everything that should have been posted by the end of a day.
    fn due_by(
        &self,
        today: CivilDate,
        calendar: Option<&BusinessCalendar>,
    ) -> Result<Vec<Due>, StoreError> {
        let first = day_of(self.row, "first_date")?;
        let last = match self.convention {
            Convention::Unadjusted => today,
            _ => today.plus_days(MOVED_AT_MOST).unwrap_or(today),
        };
        let Ok(days) = DatePeriod::new(first, last) else {
            return Ok(Vec::new());
        };
        let mut due = Vec::new();
        for one in self.rule.within(days).map_err(said)? {
            let one = self.moved(one.day, calendar)?;
            if one.posts_on <= today {
                due.push(one);
            } else if one.day > today {
                break;
            }
        }
        Ok(due)
    }

    /// The first that is posted after a day.
    fn next_after(
        &self,
        today: CivilDate,
        calendar: Option<&BusinessCalendar>,
    ) -> Result<Option<Due>, StoreError> {
        let mut from = today.plus_days(-MOVED_AT_MOST).unwrap_or(today);
        while let Some(one) = self.rule.after(from).map_err(said)? {
            let due = self.moved(one.day, calendar)?;
            if due.posts_on > today {
                return Ok(Some(due));
            }
            from = one.day;
        }
        Ok(None)
    }

    fn reference(&self, day: CivilDate) -> String {
        format!("{}/{day}", field(self.row, "id"))
    }
}

/// The references that were posted already.
fn posted(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<BTreeSet<String>, StoreError> {
    Ok(recorded(graph, scope)?
        .iter()
        .filter(|entry| field(entry, "source_module") == SOURCE)
        .map(|entry| field(entry, "reference_number").to_owned())
        .collect())
}

fn kept(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows = Records::new(graph, REPEATING_ENTRY).every(scope)?;
    rows.sort_by(|one, other| field(one, "id").cmp(field(other, "id")));
    Ok(rows)
}

fn running(row: &Value) -> bool {
    field(row, "stopped_at").is_empty()
}

fn today_of(today: &str) -> Result<CivilDate, StoreError> {
    read_date(today).map_err(|_| StoreError::Graph("the day of today cannot be read".into()))
}

/// `GET /accounting/repeating-entries`: each one, when it comes next, and what waits.
pub fn list(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    today: &str,
) -> Result<Value, StoreError> {
    let today = today_of(today)?;
    let rows = kept(graph, scope)?;
    if rows.is_empty() {
        return Ok(json!({"entries": []}));
    }
    let calendar = working_days(graph, scope)?;
    let posted = posted(graph, scope)?;
    let shown =
        |due: &Due| json!({"date": due.day.to_string(), "posts_on": due.posts_on.to_string()});
    let mut entries = Vec::with_capacity(rows.len());
    for row in &rows {
        let one = Repeating::read(row)?;
        let (mut next, mut waiting) = (Value::Null, Vec::new());
        if running(row) {
            next = one
                .next_after(today, calendar.as_ref())?
                .as_ref()
                .map_or(Value::Null, shown);
            waiting = one.due_by(today, calendar.as_ref())?;
            waiting.retain(|due| !posted.contains(&one.reference(due.day)));
        }
        let own = format!("{}/", field(row, "id"));
        let mut entry = row.clone();
        entry["next"] = next;
        entry["waiting"] = waiting.iter().map(shown).collect();
        entry["posted"] = json!(posted.iter().filter(|one| one.starts_with(&own)).count());
        entry["skipped"] = field(row, "skipped")
            .split(',')
            .filter(|day| !day.is_empty())
            .collect();
        entries.push(entry);
    }
    Ok(json!({"entries": entries}))
}

/// `POST /accounting/repeating-entries`: write one down. Nothing is posted yet.
pub fn create(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: &str,
) -> Result<Value, StoreError> {
    let description = text(payload, "description").trim().to_owned();
    if description.is_empty() {
        return Err(refused("Say what the entry is for."));
    }
    let lines = validated_for_book(graph, scope, payload)?;
    let row = json!({
        "description": description,
        "lines": lines,
        "unit": text(payload, "unit"),
        "every": number::<u16>(payload, "every")?.unwrap_or(1),
        "first_date": text(payload, "first_date").trim(),
        "last_date": text(payload, "last_date").trim(),
        "times": number::<u32>(payload, "times")?,
        "last_day_of_month": payload["last_day_of_month"] == json!(true),
        "closed_day": or_default(payload, "closed_day", "keep"),
        "skipped": "",
        "stopped_at": "",
        // the money its amounts are in, so that a later change of the Book's money is not read as the same amount in another
        "currency": CurrencyHistory::read(graph, scope)?.present().unwrap_or(""),
        "created_on": today,
    });
    // everything that can be wrong with the rule is said now and not on the day it is due
    let one = Repeating::read(&row)?;
    let first = day_of(&row, "first_date")?;
    one.moved(first, working_days(graph, scope)?.as_ref())?;
    Records::new(graph, REPEATING_ENTRY).create(scope, &row)
}

fn found(graph: &(impl Graph + ?Sized), scope: &BookScope, id: &str) -> Result<Value, StoreError> {
    let row = Records::new(graph, REPEATING_ENTRY).get(scope, id)?;
    if running(&row) {
        Ok(row)
    } else {
        Err(refused("This entry was stopped already."))
    }
}

/// `POST /accounting/repeating-entries/{id}/stop`: no more of it is posted, also not what waits. What was posted stays.
pub fn stop(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    today: &str,
) -> Result<Value, StoreError> {
    found(graph, scope, id)?;
    Records::new(graph, REPEATING_ENTRY).update(scope, id, &json!({"stopped_at": today}))
}

/// `POST /accounting/repeating-entries/{id}/skip`: leave out the one of this date.
pub fn skip(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let row = found(graph, scope, id)?;
    let day = day_of(payload, "date")?;
    let one = Repeating::read(&row)?;
    let on_it = DatePeriod::new(day, day).map_err(|error| refused(&error.to_string()))?;
    if one.rule.within(on_it).map_err(said)?.is_empty() {
        return Err(refused(&format!("This entry has nothing on {day}.")));
    }
    if posted(graph, scope)?.contains(&one.reference(day)) {
        return Err(refused(&format!(
            "The entry of {day} was posted already. Reverse it in the journal."
        )));
    }
    let mut skipped: Vec<&str> = field(&row, "skipped")
        .split(',')
        .filter(|day| !day.is_empty())
        .collect();
    let day = day.to_string();
    skipped.push(&day);
    Records::new(graph, REPEATING_ENTRY).update(scope, id, &json!({"skipped": skipped.join(",")}))
}

/// `POST /accounting/repeating-entries/post`: post everything that is due. One that cannot be posted does not stop the others.
pub fn post_due(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    today: &str,
    now: &str,
) -> Result<Value, StoreError> {
    let today = today_of(today)?;
    let mut rows = kept(graph, scope)?;
    rows.retain(running);
    let (mut made, mut waiting) = (Vec::new(), Vec::new());
    if rows.is_empty() {
        return Ok(json!({"posted": made, "waiting": waiting, "more": false}));
    }
    let calendar = working_days(graph, scope)?;
    let done = posted(graph, scope)?;
    let money = CurrencyHistory::read(graph, scope)?;
    let mut more = false;
    for row in &rows {
        let one = Repeating::read(row)?;
        let written_in = match field(row, "currency") {
            "" => money.first().unwrap_or(""),
            code => code,
        };
        let other_money = money.present().filter(|present| *present != written_in);
        for due in one.due_by(today, calendar.as_ref())? {
            let reference = one.reference(due.day);
            if done.contains(&reference) {
                continue;
            }
            if made.len() + waiting.len() >= AT_ONCE {
                more = true;
                break;
            }
            let result = match other_money {
                Some(present) => Err(refused(&format!(
                    "Its amounts are in {written_in} and the Book keeps {present} now. Stop it, and write it down again in {present}."
                ))),
                None => create_entry(
                    graph,
                    scope,
                    &json!({
                        "entry_date": due.posts_on.to_string(),
                        "description": field(row, "description"),
                        "reference_number": reference,
                        "source_module": SOURCE,
                        "status": "posted",
                        "created_at": now,
                        "updated_at": now,
                        "lines": row["lines"],
                    }),
                ),
            };
            let mut told = json!({
                "id": row["id"],
                "description": row["description"],
                "date": due.day.to_string(),
                "posts_on": due.posts_on.to_string(),
            });
            match result {
                Ok(entry) => {
                    told["entry_id"] = entry["id"].clone();
                    made.push(told);
                }
                Err(StoreError::Invalid(why)) => {
                    told["why"] = json!(why);
                    waiting.push(told);
                }
                // somebody else posted the same one a moment ago
                Err(StoreError::Conflict(_))
                    if posted(graph, scope)?.contains(&one.reference(due.day)) => {}
                Err(error) => return Err(error),
            }
        }
    }
    Ok(json!({"posted": made, "waiting": waiting, "more": more}))
}

/// What is due in a period and not in the journal, by its description. A period is not closed over it.
pub fn waiting_in(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    period: DatePeriod,
    today: &str,
) -> Result<Vec<String>, StoreError> {
    let today = today_of(today)?;
    let mut rows = kept(graph, scope)?;
    rows.retain(running);
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let calendar = working_days(graph, scope)?;
    let posted = posted(graph, scope)?;
    let mut waiting = Vec::new();
    for row in &rows {
        let one = Repeating::read(row)?;
        for due in one.due_by(today, calendar.as_ref())? {
            if period.contains(due.posts_on) && !posted.contains(&one.reference(due.day)) {
                waiting.push(format!("{} of {}", field(row, "description"), due.day));
            }
        }
    }
    Ok(waiting)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::seed_opening_chart;
    use crate::ledger_book::{list_accounts, reverse_entry};
    use vimbai_store::fake::MemoryGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    struct Book {
        graph: MemoryGraph,
        cost: String,
        bank: String,
    }

    fn book() -> Book {
        let graph = MemoryGraph::new();
        seed_opening_chart(&graph, &scope(), "business").expect("a chart");
        let accounts = list_accounts(&graph, &scope()).expect("accounts");
        let of = |kind: &str| {
            let mut rows = accounts.as_array().expect("rows").iter();
            let row = rows.find(|row| field(row, "account_type").eq_ignore_ascii_case(kind));
            field(row.expect("an account"), "account_number").to_owned()
        };
        Book {
            cost: of("expense"),
            bank: of("asset"),
            graph,
        }
    }

    impl Book {
        fn rent(&self, change: Value) -> Value {
            let mut rent = json!({
                "description": "Rent", "unit": "month", "first_date": "2027-01-31",
                "lines": [
                    {"account_number": self.cost, "debit": "750.00", "credit": "0"},
                    {"account_number": self.bank, "debit": "0", "credit": "750.00"},
                ],
            });
            for (key, value) in change.as_object().expect("fields") {
                rent[key] = value.clone();
            }
            rent
        }

        fn keep(&self, change: Value) -> Result<String, StoreError> {
            let kept = create(&self.graph, &scope(), &self.rent(change), "2027-01-01")?;
            Ok(field(&kept, "id").to_owned())
        }

        fn post(&self, today: &str) -> Value {
            post_due(&self.graph, &scope(), today, today).expect("posted")
        }

        fn days(&self) -> Vec<String> {
            let mut days: Vec<String> = recorded(&self.graph, &scope())
                .expect("entries")
                .iter()
                .map(|entry| field(entry, "entry_date").to_owned())
                .collect();
            days.sort();
            days
        }

        fn shown(&self, today: &str) -> Value {
            list(&self.graph, &scope(), today).expect("a list")["entries"][0].clone()
        }
    }

    #[test]
    fn rent_is_posted_on_its_day_every_month_and_never_twice() {
        let book = book();
        book.keep(json!({})).expect("kept");
        let shown = book.shown("2027-01-30");
        assert_eq!(shown["next"]["date"], json!("2027-01-31"));
        assert_eq!(shown["waiting"], json!([]));
        assert_eq!(book.post("2027-01-30")["posted"], json!([]));

        // nobody looked for two months
        let made = book.post("2027-03-31");
        assert_eq!(made["posted"].as_array().map(Vec::len), Some(3), "{made}");
        assert_eq!(book.days(), ["2027-01-31", "2027-02-28", "2027-03-31"]);
        assert_eq!(book.post("2027-03-31")["posted"], json!([]));
        assert_eq!(book.days().len(), 3);
        let shown = book.shown("2027-03-31");
        assert_eq!(shown["posted"], json!(3));
        assert_eq!(shown["next"]["date"], json!("2027-04-30"));
    }

    #[test]
    fn one_that_was_reversed_is_not_posted_again() {
        let book = book();
        book.keep(json!({})).expect("kept");
        let made = book.post("2027-01-31");
        let entry = made["posted"][0]["entry_id"].as_str().expect("an entry");
        reverse_entry(&book.graph, &scope(), entry, None).expect("reversed");
        assert_eq!(book.post("2027-02-01")["posted"], json!([]));
        assert_eq!(book.days().len(), 2);
    }

    #[test]
    fn it_ends_when_it_was_told_to() {
        for (change, count) in [
            (json!({"times": 2}), 2),
            (json!({"last_date": "2027-03-30"}), 2),
            (json!({"last_date": "2027-03-31"}), 3),
            (json!({"unit": "week", "every": 2, "times": 4}), 4),
            (json!({"unit": "year"}), 1),
            (json!({"every": "3"}), 4),
        ] {
            let book = book();
            book.keep(change.clone()).expect("kept");
            let made = book.post("2027-12-31");
            let posted = made["posted"].as_array().map(Vec::len);
            assert_eq!(posted, Some(count), "{change}");
        }
    }

    #[test]
    fn the_last_day_of_a_month_is_only_kept_when_that_was_chosen() {
        let last = |change: Value| {
            let book = book();
            book.keep(change).expect("kept");
            book.shown("2027-02-28")["next"]["date"].clone()
        };
        let from = "2027-02-28";
        assert_eq!(last(json!({"first_date": from})), json!("2027-03-28"));
        assert_eq!(
            last(json!({"first_date": from, "last_day_of_month": true})),
            json!("2027-03-31")
        );
        let middle = json!({"first_date": "2027-02-15", "last_day_of_month": true});
        assert!(book().keep(middle).is_err());
    }

    #[test]
    fn a_day_the_business_is_closed_is_kept_or_moved() {
        let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
        // 31 January 2027 is a Sunday
        for (closed_day, posted_on) in [
            ("keep", "2027-01-31"),
            ("next", "2027-01-29"),
            ("previous", "2027-01-29"),
        ] {
            let book = book();
            let change = json!({"closed_day": closed_day, "times": 1});
            if closed_day != "keep" {
                assert!(book.keep(change.clone()).is_err(), "nobody said the days");
            }
            let week = json!({"days": days});
            vimbai_books::configuration::working_days::state_week(
                &book.graph,
                &scope(),
                &week,
                "2027-01-01",
            )
            .expect("a week");
            book.keep(change).expect("kept");
            assert_eq!(
                book.shown("2027-01-28")["next"]["posts_on"],
                json!(posted_on)
            );
            book.post("2027-01-31");
            assert_eq!(book.days(), [posted_on]);
        }
    }

    #[test]
    fn one_can_be_left_out_and_all_can_be_stopped() {
        let book = book();
        let id = book.keep(json!({})).expect("kept");
        let leave = |day: &str| skip(&book.graph, &scope(), &id, &json!({"date": day}));
        assert!(leave("2027-02-27").is_err());
        leave("2027-02-28").expect("left out");
        assert!(leave("2027-02-28").is_err());
        book.post("2027-03-31");
        assert_eq!(book.days(), ["2027-01-31", "2027-03-31"]);
        assert!(leave("2027-03-31").is_err(), "posted already");

        stop(&book.graph, &scope(), &id, "2027-05-02").expect("stopped");
        assert_eq!(book.post("2027-12-31")["posted"], json!([]));
        let shown = book.shown("2027-12-31");
        assert_eq!(shown["waiting"], json!([]));
        assert_eq!(shown["next"], Value::Null);
        assert_eq!(shown["posted"], json!(2));
        assert!(stop(&book.graph, &scope(), &id, "2027-05-02").is_err());
        assert_eq!(book.days().len(), 2);
    }

    #[test]
    fn one_in_a_closed_month_waits_and_the_others_are_posted() {
        let book = book();
        book.keep(json!({})).expect("kept");
        let close = json!({"period": "2027-01", "closes_on": "2027-02-01"});
        crate::periods::close_period(&book.graph, &scope(), &close).expect("closed");
        let made = book.post("2027-02-28");
        assert_eq!(made["posted"].as_array().map(Vec::len), Some(1));
        let why = made["waiting"][0]["why"].as_str().expect("a reason");
        assert!(why.contains("2027-01 is closed"), "{why}");
        assert_eq!(
            book.shown("2027-02-28")["waiting"][0]["date"],
            json!("2027-01-31")
        );
    }

    #[test]
    fn a_period_is_told_what_still_waits_in_it() {
        let book = book();
        book.keep(json!({})).expect("kept");
        let days = |first: &str, last: &str| {
            DatePeriod::new(
                read_date(first).expect("a day"),
                read_date(last).expect("a day"),
            )
            .expect("days")
        };
        let waiting = |today: &str| {
            let january = days("2027-01-01", "2027-01-31");
            waiting_in(&book.graph, &scope(), january, today).expect("a list")
        };
        assert!(waiting("2027-01-30").is_empty());
        assert_eq!(waiting("2027-02-01"), ["Rent of 2027-01-31"]);
        book.post("2027-02-01");
        assert!(waiting("2027-02-01").is_empty());
    }

    #[test]
    fn what_cannot_be_is_refused_when_it_is_written_down() {
        let book = book();
        for change in [
            json!({"description": " "}),
            json!({"unit": "fortnight"}),
            json!({"every": 0}),
            json!({"every": "many"}),
            json!({"first_date": "2027-02-30"}),
            json!({"last_date": "2026-12-31"}),
            json!({"last_date": "2027-12-31", "times": 3}),
            json!({"closed_day": "whenever"}),
            json!({"lines": [{"account_number": book.cost, "debit": "750.00", "credit": "0"}]}),
            json!({"lines": [
                {"account_number": "none", "debit": "1.00", "credit": "0"},
                {"account_number": book.bank, "debit": "0", "credit": "1.00"},
            ]}),
        ] {
            let refused = book.keep(change.clone());
            assert!(matches!(refused, Err(StoreError::Invalid(_))), "{change}");
        }
        assert_eq!(
            list(&book.graph, &scope(), "2027-01-01").expect("a list"),
            json!({"entries": []})
        );
    }

    #[test]
    fn amounts_in_a_money_the_book_no_longer_keeps_are_not_posted() {
        let book = book();
        let id = book.keep(json!({"currency": "EUR"})).expect("kept");
        let change = json!({
            "position": 1, "from_currency": "USD", "to_currency": "EUR", "exchange_rate": "0.9",
            "changed_at": "2027-01-15", "reason": "", "journal_heads": [],
        });
        Records::new(&book.graph, vimbai_store::BOOK_CURRENCY_CHANGE)
            .create(&scope(), &change)
            .expect("a change");
        let made = book.post("2027-01-31");
        assert_eq!(made["posted"], json!([]));
        let why = made["waiting"][0]["why"].as_str().expect("a reason");
        assert!(why.contains("in USD and the Book keeps EUR"), "{why}");
        stop(&book.graph, &scope(), &id, "2027-01-31").expect("stopped");
        // written down again after the change, it is in the new money
        book.keep(json!({})).expect("kept");
        assert_eq!(
            book.post("2027-01-31")["posted"].as_array().map(Vec::len),
            Some(1)
        );
    }
}

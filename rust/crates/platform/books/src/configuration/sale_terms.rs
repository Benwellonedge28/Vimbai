//! The terms of a sale paid over several months: who buys, what, the price, the instalments and their days, and how the terms changed.
//!
//! The Book is the seller. A sale is known by the number the Book gives it; a second statement under the same number is a new revision
//! from a day, and the earlier one still governs the days before it. Every revision keeps the day it was recorded, so the terms can be
//! read as they were known on any day. Nothing here posts or bills: the schedule says what each instalment is and when it is due, and
//! whether it is due on the day asked. What was paid is the ledger's to say.

use serde_json::{json, Value};

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::Money;
use vimbai_contracts::amendments::validate_lineage;
use vimbai_contracts::consideration::MonetaryConsideration;
use vimbai_contracts::historical::{terms_on, ContractRevision};
use vimbai_contracts::identity::{ContractId, ContractRevisionId};
use vimbai_contracts::parties::{Party, PartyRole};
use vimbai_contracts::payment_terms::{reshape, schedule, Instalment, InstalmentPlan, Reshape};
use vimbai_contracts::terms::SaleTerms;
use vimbai_contracts::ContractError;
use vimbai_jurisdiction::identity::JurisdictionId;
use vimbai_jurisdiction::registry::bundled;
use vimbai_jurisdiction::temporal::TemporalQuery;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, SALE_TERMS};

use crate::configuration::places::{name_of, place_of_code};
use crate::configuration::settings::places;

fn mistake(error: ContractError) -> StoreError {
    let words = error.to_string();
    let mut letters = words.chars();
    let first = letters
        .next()
        .map(|one| one.to_uppercase().to_string())
        .unwrap_or_default();
    refused(&format!("{first}{}.", letters.as_str()))
}

fn day_of(payload: &Value, key: &str) -> Result<Option<CivilDate>, StoreError> {
    let written = text(payload, key);
    let written = written.trim().split('T').next().unwrap_or_default();
    if written.is_empty() {
        return Ok(None);
    }
    read_date(written).map(Some).map_err(|_| {
        refused(&format!(
            "A day reads like 2026-12-28, and {written:?} does not."
        ))
    })
}

fn whole(payload: &Value, key: &str, words: &str) -> Result<u32, StoreError> {
    let read = match &payload[key] {
        Value::Number(number) => number.as_u64().map(|one| one.to_string()),
        Value::String(written) => Some(written.trim().to_owned()),
        _ => None,
    };
    read.and_then(|written| written.parse::<u32>().ok())
        .ok_or_else(|| refused(words))
}

fn stored_day(row: &Value, key: &str) -> Result<CivilDate, StoreError> {
    read_date(field(row, key))
        .map_err(|_| StoreError::Graph(format!("a sale's terms have no {key}")))
}

/// A stored revision, read back into the terms it says.
fn revision_of(scope: &BookScope, row: &Value) -> Result<ContractRevision, StoreError> {
    let broken =
        |what: &str| StoreError::Graph(format!("a sale's terms have {what} that cannot be read"));
    let contract = ContractId::new(&scope.book_id, field(row, "number")).map_err(mistake)?;
    let number = field(row, "revision")
        .parse::<u32>()
        .map_err(|_| broken("a revision"))?;
    let price = Money::parse(field(row, "price")).map_err(|_| broken("a price"))?;
    let decimals = field(row, "places")
        .parse::<i64>()
        .map_err(|_| broken("decimal places"))?;
    let count = field(row, "instalments")
        .parse::<u32>()
        .map_err(|_| broken("a count of instalments"))?;
    let every = field(row, "every_months")
        .parse::<u32>()
        .map_err(|_| broken("a gap between instalments"))?;
    let law = field(row, "governing_law");
    Ok(ContractRevision {
        id: ContractRevisionId::new(contract, number).map_err(mistake)?,
        effective_from: stored_day(row, "from")?,
        recorded_on: stored_day(row, "recorded_on")?,
        terms: SaleTerms {
            parties: vec![
                Party::new(PartyRole::Seller, &scope.book_id).map_err(mistake)?,
                Party::new(PartyRole::Buyer, field(row, "customer")).map_err(mistake)?,
            ],
            price: MonetaryConsideration::new(price, field(row, "currency"), decimals)
                .map_err(mistake)?,
            plan: InstalmentPlan::new(count, stored_day(row, "first_due")?, every)
                .map_err(mistake)?,
            governing_law: if law.is_empty() {
                None
            } else {
                Some(JurisdictionId::read(law).map_err(|_| broken("a governing law"))?)
            },
            description: field(row, "description").to_owned(),
        },
    })
}

pub(crate) fn rows_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    number: &str,
) -> Result<Vec<Value>, StoreError> {
    let mut rows: Vec<Value> = Records::new(graph, SALE_TERMS)
        .every(scope)?
        .into_iter()
        .filter(|row| field(row, "number") == number)
        .collect();
    rows.sort_by_key(|row| field(row, "revision").parse::<u32>().unwrap_or_default());
    Ok(rows)
}

fn reshape_of(row: &Value) -> Result<Option<Reshape>, StoreError> {
    match field(row, "reshape") {
        "" => Ok(None),
        key => Reshape::read(key).map(Some).map_err(mistake),
    }
}

/// The instalments under revision `upto`, worked out from the first revision through each change in turn: a change keeps what fell
/// due before its day and reshapes the rest as the person who made it chose.
fn chained(
    revisions: &[(ContractRevision, Option<Reshape>)],
    upto: u32,
) -> Result<Vec<Instalment>, StoreError> {
    let mut found: Vec<Instalment> = Vec::new();
    for (revision, how) in revisions
        .iter()
        .filter(|(one, _)| one.id.revision() <= upto)
    {
        let terms = &revision.terms;
        found = match how {
            None => schedule(&terms.price, &terms.plan),
            Some(how) => reshape(
                &found,
                revision.effective_from,
                &terms.price,
                *how,
                &terms.plan,
            ),
        }
        .map_err(mistake)?;
    }
    Ok(found)
}

/// The terms of a sale, a first time or again from a day. A new number starts revision 1; a known number adds the next revision,
/// which governs from its `from` day and leaves earlier days to the revisions before it. Fields left out of a later revision keep
/// the earlier revision's terms.
pub fn state(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let number = text(payload, "number").trim().to_owned();
    if number.is_empty() || number.contains('/') {
        return Err(refused(
            "Give the sale a number of your own, such as S-1, without a slash.",
        ));
    }
    let earlier = rows_of(graph, scope, &number)?;
    let last = earlier.last().cloned().unwrap_or(Value::Null);
    let given = |key: &str| {
        let said = text(payload, key).trim().to_owned();
        if said.is_empty() {
            field(&last, key).to_owned()
        } else {
            said
        }
    };
    let customer = given("customer");
    if customer.is_empty() {
        return Err(refused("Say who buys."));
    }
    let description = given("description");
    if description.is_empty() {
        return Err(refused("Say what is sold."));
    }
    let currency = given("currency").to_uppercase();
    let decimals = places(graph, scope, &currency).map_err(|_| {
        refused(&format!(
            "{currency:?} is not a currency Vimbai knows or this Book keeps; name one like USD."
        ))
    })?;
    let price = Money::parse(&given("price"))
        .map_err(|_| refused("Give the price as an amount, like 6000.00."))?;
    MonetaryConsideration::new(price.clone(), &currency, decimals).map_err(mistake)?;
    let count = if text(payload, "instalments").trim().is_empty()
        && payload["instalments"].is_null()
        && !last.is_null()
    {
        whole(&last, "instalments", "")?
    } else {
        whole(
            payload,
            "instalments",
            "Say in how many instalments the price is paid, like 6.",
        )?
    };
    let every =
        if payload["every_months"].is_null() && text(payload, "every_months").trim().is_empty() {
            if last.is_null() {
                1
            } else {
                whole(&last, "every_months", "")?
            }
        } else {
            whole(
                payload,
                "every_months",
                "Say how many months apart the instalments are, like 1.",
            )?
        };
    let first_due = match day_of(payload, "first_due")? {
        Some(day) => day,
        None if !last.is_null() => stored_day(&last, "first_due")?,
        None => return Err(refused("Say the day the first instalment is due.")),
    };
    let from = day_of(payload, "from")?.unwrap_or(today);
    let register = bundled();
    let law = match (
        text(payload, "governing_law").trim(),
        text(payload, "governing_law_code").trim(),
    ) {
        ("", "") => field(&last, "governing_law").to_owned(),
        ("none", _) | (_, "none") => String::new(),
        (_, code) if !code.is_empty() => place_of_code(register, code, from)?.to_string(),
        (named, _) => {
            let place = JurisdictionId::read(named).map_err(|_| {
                refused("Name the place whose law governs the sale by its two letters, like ZW.")
            })?;
            register
                .revisions(&place)
                .map_err(|_| refused(&format!("No place is known as {named}.")))?;
            place.to_string()
        }
    };
    let mut held: Vec<(ContractRevision, Option<Reshape>)> = Vec::new();
    for one in &earlier {
        held.push((revision_of(scope, one)?, reshape_of(one)?));
    }
    let before = match held.last() {
        Some((last_one, _)) => chained(&held, last_one.id.revision())?,
        None => Vec::new(),
    };
    let said_how = text(payload, "reshape").trim().to_owned();
    let how = if before.iter().any(|one| one.due < from) {
        if said_how.is_empty() {
            return Err(refused(&format!(
                "Some instalments of {number} fall due before {from}. Say how the rest is reshaped: catch_up, spread or new_plan."
            )));
        }
        Reshape::read(&said_how).map_err(mistake)?.key().to_owned()
    } else {
        String::new()
    };
    let row = json!({
        "id": vimbai_common::ids::service_id(),
        "reshape": how,
        "number": number,
        "revision": (earlier.len() + 1).to_string(),
        "customer": customer,
        "description": description,
        "price": price.to_fixed(decimals),
        "currency": currency,
        "places": decimals.to_string(),
        "instalments": count.to_string(),
        "every_months": every.to_string(),
        "first_due": first_due.to_string(),
        "governing_law": law,
        "from": from.to_string(),
        "recorded_on": today.to_string(),
        "recorded_at": now,
        "recorded_by": scope.user_id,
    });
    let mut revisions: Vec<ContractRevision> = earlier
        .iter()
        .map(|one| revision_of(scope, one))
        .collect::<Result<_, _>>()?;
    let next = revision_of(scope, &row)?;
    next.terms.clone().check().map_err(mistake)?;
    schedule(&next.terms.price, &next.terms.plan).map_err(mistake)?;
    if let Some(previous) = revisions.last() {
        if next.effective_from < previous.effective_from {
            return Err(refused(&format!(
                "Revision {} of {number} governs from {}; a new revision governs from that day or later.",
                previous.id.revision(),
                previous.effective_from
            )));
        }
    }
    revisions.push(next.clone());
    validate_lineage(&revisions).map_err(mistake)?;
    let next_number = next.id.revision();
    held.push((next, reshape_of(&row)?));
    chained(&held, next_number)?;
    Records::new(graph, SALE_TERMS).create(scope, &row)?;
    read_one(graph, scope, &number, from.max(today), today)
}

fn terms_json(register_day: CivilDate, revision: &ContractRevision, how: Option<Reshape>) -> Value {
    let register = bundled();
    let law = revision.terms.governing_law.as_ref().map(|place| {
        json!({
            "place": place.to_string(),
            "name": name_of(register, place, TemporalQuery::on(register_day)),
        })
    });
    json!({
        "revision": revision.id.revision(),
        "from": revision.effective_from.to_string(),
        "recorded_on": revision.recorded_on.to_string(),
        "customer": revision.terms.parties.iter().find(|one| one.role == PartyRole::Buyer).map(|one| one.reference.clone()),
        "description": revision.terms.description,
        "price": revision.terms.price.amount.to_fixed(revision.terms.price.places),
        "currency": revision.terms.price.currency,
        "instalments": revision.terms.plan.count,
        "every_months": revision.terms.plan.every_months,
        "first_due": revision.terms.plan.first_due.to_string(),
        "governing_law": law,
        "reshape": how.map(Reshape::key),
    })
}

/// One sale: the terms that govern a day as they were known on another, each instalment with its day, its amount and whether it is
/// due on that day, and every revision recorded by then.
pub fn read_one(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    number: &str,
    day: CivilDate,
    known_on: CivilDate,
) -> Result<Value, StoreError> {
    let rows = rows_of(graph, scope, number)?;
    if rows.is_empty() {
        return Err(StoreError::NotFound);
    }
    let revisions: Vec<ContractRevision> = rows
        .iter()
        .map(|one| revision_of(scope, one))
        .collect::<Result<_, _>>()?;
    let mut known: Vec<(ContractRevision, Option<Reshape>)> = Vec::new();
    for (revision, row) in revisions.iter().zip(&rows) {
        if revision.recorded_on <= known_on {
            known.push((revision.clone(), reshape_of(row)?));
        }
    }
    let governing = match terms_on(&revisions, day, known_on) {
        Ok(one) => one,
        Err(_) => {
            return Ok(json!({
                "number": number,
                "date": day.to_string(),
                "known_on": known_on.to_string(),
                "terms": Value::Null,
                "note": format!("No terms of {number} govern {day} as known on {known_on}."),
                "revisions": known.iter().map(|(one, how)| terms_json(day, one, *how)).collect::<Vec<_>>(),
            }))
        }
    };
    let parts = chained(&known, governing.id.revision())?;
    let how = known
        .iter()
        .find(|(one, _)| one.id == governing.id)
        .and_then(|(_, how)| *how);
    let places = governing.terms.price.places;
    let due = parts.iter().filter(|one| one.due <= day);
    let due_so_far = Money::sum(due.map(|one| &one.amount));
    Ok(json!({
        "number": number,
        "date": day.to_string(),
        "known_on": known_on.to_string(),
        "terms": terms_json(day, governing, how),
        "schedule": parts.iter().map(|one| json!({
            "number": one.number,
            "due": one.due.to_string(),
            "amount": one.amount.to_fixed(places),
            "state": if one.due <= day { "due" } else { "not yet due" },
        })).collect::<Vec<_>>(),
        "due_so_far": due_so_far.to_fixed(places),
        "still_to_fall_due": governing.terms.price.amount.minus(&due_so_far).to_fixed(places),
        "revisions": known.iter().map(|(one, how)| terms_json(day, one, *how)).collect::<Vec<_>>(),
        "note": "This says what is due under the terms, not what was paid.",
    }))
}

/// `GET /accounting/sale-terms`: every sale, with the terms recorded last.
pub fn read(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: CivilDate,
) -> Result<Value, StoreError> {
    let number = text(query, "number").trim().to_owned();
    if !number.is_empty() {
        let day = day_of(query, "date")?.unwrap_or(today);
        let known_on = day_of(query, "known_on")?.unwrap_or(today);
        return read_one(graph, scope, &number, day, known_on);
    }
    let mut numbers: Vec<String> = Records::new(graph, SALE_TERMS)
        .every(scope)?
        .iter()
        .map(|row| field(row, "number").to_owned())
        .collect();
    numbers.sort();
    numbers.dedup();
    let mut sales = Vec::new();
    for number in numbers {
        let rows = rows_of(graph, scope, &number)?;
        if let Some(last) = rows.last() {
            let mut latest = terms_json(today, &revision_of(scope, last)?, reshape_of(last)?);
            latest["number"] = json!(number);
            sales.push(latest);
        }
    }
    Ok(json!({ "date": today.to_string(), "sales": sales }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    const NOW: &str = "2026-12-29T10:00:00Z";

    fn day(text: &str) -> CivilDate {
        read_date(text).expect("a day")
    }

    fn book() -> (MemoryGraph, BookScope) {
        (MemoryGraph::new(), BookScope::new("user-1", "book-1"))
    }

    fn van() -> Value {
        json!({
            "number": "S-1", "customer": "Chipo Moyo", "description": "a delivery van",
            "price": "6000", "currency": "USD", "instalments": 6, "first_due": "2027-01-31",
            "from": "2027-01-01", "governing_law_code": "ZW",
        })
    }

    #[test]
    fn a_sale_over_six_months_falls_due_month_by_month_and_adds_up_to_the_price() {
        let (graph, scope) = book();
        state(&graph, &scope, &van(), day("2026-12-29"), NOW).expect("stated");
        let on =
            read_one(&graph, &scope, "S-1", day("2027-03-15"), day("2027-03-15")).expect("read");
        let days: Vec<&str> = on["schedule"]
            .as_array()
            .expect("a schedule")
            .iter()
            .map(|one| one["due"].as_str().expect("a day"))
            .collect();
        assert_eq!(
            days,
            [
                "2027-01-31",
                "2027-02-28",
                "2027-03-31",
                "2027-04-30",
                "2027-05-31",
                "2027-06-30"
            ]
        );
        assert_eq!(on["due_so_far"], json!("2000.00"));
        assert_eq!(on["still_to_fall_due"], json!("4000.00"));
        assert_eq!(on["terms"]["governing_law"]["name"], json!("Zimbabwe"));
    }

    #[test]
    fn an_amendment_from_april_leaves_the_earlier_months_and_earlier_readers_as_they_were() {
        let (graph, scope) = book();
        state(&graph, &scope, &van(), day("2026-12-29"), NOW).expect("stated");
        state(
            &graph,
            &scope,
            &json!({"number": "S-1", "price": "5400", "from": "2027-04-01", "reshape": "spread"}),
            day("2027-03-10"),
            NOW,
        )
        .expect("amended");
        let february =
            read_one(&graph, &scope, "S-1", day("2027-02-15"), day("2027-06-30")).expect("read");
        assert_eq!(february["terms"]["revision"], json!(1));
        let may =
            read_one(&graph, &scope, "S-1", day("2027-05-15"), day("2027-06-30")).expect("read");
        assert_eq!(
            (
                may["terms"]["revision"].clone(),
                may["terms"]["price"].clone()
            ),
            (json!(2), json!("5400.00"))
        );
        assert_eq!(may["terms"]["customer"], json!("Chipo Moyo"));
        let amounts: Vec<&str> = may["schedule"]
            .as_array()
            .expect("a schedule")
            .iter()
            .map(|one| one["amount"].as_str().expect("an amount"))
            .collect();
        assert_eq!(
            amounts,
            ["1000.00", "1000.00", "1000.00", "800.00", "800.00", "800.00"]
        );
        assert_eq!(may["terms"]["reshape"], json!("spread"));
        let as_known_in_march =
            read_one(&graph, &scope, "S-1", day("2027-05-15"), day("2027-03-01")).expect("read");
        assert_eq!(as_known_in_march["terms"]["revision"], json!(1));
        assert_eq!(
            as_known_in_march["revisions"].as_array().map(Vec::len),
            Some(1)
        );
    }

    #[test]
    fn a_change_after_instalments_fell_due_waits_for_the_person_to_choose_how_the_rest_is_reshaped()
    {
        let (graph, scope) = book();
        state(&graph, &scope, &van(), day("2026-12-29"), NOW).expect("stated");
        let lower = json!({"number": "S-1", "price": "5400", "from": "2027-04-01"});
        assert!(state(&graph, &scope, &lower, day("2027-03-10"), NOW).is_err());
        let mut caught_up = lower.clone();
        caught_up["reshape"] = json!("catch_up");
        let answer = state(&graph, &scope, &caught_up, day("2027-03-10"), NOW).expect("caught up");
        assert_eq!(answer["schedule"][3]["amount"], json!("400.00"), "{answer}");
        let mut renewed = json!({"number": "S-1", "price": "5400", "from": "2027-05-01", "reshape": "new_plan",
                                 "instalments": 2, "first_due": "2027-05-31"});
        let answer = state(&graph, &scope, &renewed, day("2027-04-10"), NOW).expect("a new plan");
        let days: Vec<&str> = answer["schedule"]
            .as_array()
            .expect("a schedule")
            .iter()
            .map(|one| one["due"].as_str().expect("a day"))
            .collect();
        assert_eq!(
            days,
            [
                "2027-01-31",
                "2027-02-28",
                "2027-03-31",
                "2027-04-30",
                "2027-05-31",
                "2027-06-30"
            ]
        );
        assert_eq!(
            answer["schedule"][4]["amount"],
            json!("1000.00"),
            "{answer}"
        );
        assert_eq!(answer["schedule"][3]["amount"], json!("400.00"), "{answer}");
        renewed["reshape"] = json!("sideways");
        assert!(state(&graph, &scope, &renewed, day("2027-04-10"), NOW).is_err());
    }

    #[test]
    fn terms_that_cannot_be_kept_are_refused() {
        let (graph, scope) = book();
        for change in [
            json!({"currency": "XYZ"}),
            json!({"price": "6000.005"}),
            json!({"price": "0"}),
            json!({"instalments": 0}),
            json!({"customer": ""}),
            json!({"number": "S/1"}),
            json!({"governing_law_code": "QQ"}),
        ] {
            let mut payload = van();
            for (key, value) in change.as_object().expect("a change") {
                payload[key] = value.clone();
            }
            assert!(
                state(&graph, &scope, &payload, day("2026-12-29"), NOW).is_err(),
                "{change}"
            );
        }
        state(&graph, &scope, &van(), day("2026-12-29"), NOW).expect("stated");
        let earlier = json!({"number": "S-1", "from": "2026-12-01"});
        assert!(state(&graph, &scope, &earlier, day("2026-12-30"), NOW).is_err());
        assert!(read_one(&graph, &scope, "S-2", day("2027-01-01"), day("2027-01-01")).is_err());
    }
}

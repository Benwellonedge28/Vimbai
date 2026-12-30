//! What happened economically, written down before anyone posts it: a sale agreed, an order taken, goods delivered or accepted,
//! money received or paid.
//!
//! An event says who took part, what moved, on what day, and when it was written down. It is never posted from here; the journal is
//! where an event becomes an entry, and a person decides that. A missing amount stays missing. Goods and money are separate legs. A
//! correction is a new event that names the one it corrects, and the events can be read as they were known on any day. The same event
//! sent twice is kept once; a different event under a reference already used is kept too, and said to conflict.

use serde_json::{json, Value};

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_contracts::identity::ContractId;
use vimbai_economic_events::corrections::{admit, Admission};
use vimbai_economic_events::effects::EconomicEffect;
use vimbai_economic_events::foundation::EconomicEvent;
use vimbai_economic_events::historical::as_known;
use vimbai_economic_events::identity::{EventId, EventNamespace};
use vimbai_economic_events::measurements::MonetaryAmount;
use vimbai_economic_events::participants::{Participant, ParticipantRole};
use vimbai_economic_events::registry::{EventTypeRegistry, Leg};
use vimbai_economic_events::relationships::fulfilment;
use vimbai_economic_events::resources::ResourceLeg;
use vimbai_economic_events::temporal::{KnowledgeTime, OccurrenceTime};
use vimbai_economic_events::EventError;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, ECONOMIC_EVENT};
use vimbai_units::quantities::Quantity;
use vimbai_units::registry::bundled;

use crate::configuration::sale_terms::rows_of;

/// Events typed in the app are written down by the app; a till or an import would be another producer with numbers of its own.
const PRODUCER: &str = "app";

fn mistake(error: EventError) -> StoreError {
    let words = error.to_string();
    let mut letters = words.chars();
    let first = letters
        .next()
        .map(|one| one.to_uppercase().to_string())
        .unwrap_or_default();
    refused(&format!("{first}{}.", letters.as_str()))
}

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 5_000_000,
        bytes: 50_000_000,
    })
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

fn id_of(scope: &BookScope, source: &str) -> Result<EventId, EventError> {
    EventId::new(EventNamespace::new(&scope.book_id, PRODUCER)?, source)
}

fn quantity_of(figure: &str, unit: &str, budget: &mut WorkBudget) -> Result<Quantity, StoreError> {
    let unit = bundled().read(unit.trim(), budget).map_err(|_| {
        refused(&format!(
            "{:?} is not a unit Vimbai knows; try each, kg or hour.",
            unit.trim()
        ))
    })?;
    Quantity::parse(figure, unit, budget).map_err(|_| {
        refused(&format!(
            "{:?} is not a quantity; write it like 6 or 2.5.",
            figure.trim()
        ))
    })
}

/// A stored event, read back into what it says.
fn event_of(
    scope: &BookScope,
    row: &Value,
    budget: &mut WorkBudget,
) -> Result<EconomicEvent, StoreError> {
    let broken =
        |what: &str| StoreError::Graph(format!("an economic event has {what} that cannot be read"));
    let day = read_date(field(row, "day")).map_err(|_| broken("a day"))?;
    let recorded =
        read_date(field(row, "recorded_on")).map_err(|_| broken("a day it was recorded"))?;
    let money = match field(row, "money") {
        "missing" => Some(MonetaryAmount::Missing),
        "invalid" => Some(MonetaryAmount::Invalid(field(row, "amount").to_owned())),
        "known" => Some(MonetaryAmount::read(
            field(row, "amount"),
            field(row, "currency"),
        )),
        _ => None,
    };
    let resources = if field(row, "resource").is_empty() {
        Vec::new()
    } else {
        let quantity = quantity_of(field(row, "quantity"), field(row, "unit"), budget)?;
        vec![ResourceLeg::new(field(row, "resource"), quantity).map_err(mistake)?]
    };
    let mut participants =
        vec![Participant::new(ParticipantRole::ReportingEntity, &scope.book_id).map_err(mistake)?];
    if !field(row, "counterparty").is_empty() {
        participants.push(
            Participant::new(ParticipantRole::Counterparty, field(row, "counterparty"))
                .map_err(mistake)?,
        );
    }
    let instant = field(row, "instant");
    Ok(EconomicEvent {
        id: id_of(scope, field(row, "reference")).map_err(mistake)?,
        kind: field(row, "kind").to_owned(),
        occurred: if instant.is_empty() {
            OccurrenceTime::OnDay(day)
        } else {
            OccurrenceTime::At {
                instant: instant.to_owned(),
                local_day: day,
            }
        },
        known: KnowledgeTime::new(None, recorded).map_err(mistake)?,
        participants,
        effect: EconomicEffect { money, resources },
        contract: match field(row, "sale") {
            "" => None,
            number => Some(ContractId::new(&scope.book_id, number).map_err(|_| broken("a sale"))?),
        },
        corrects: match field(row, "corrects") {
            "" => None,
            reference => Some(id_of(scope, reference).map_err(mistake)?),
        },
        description: field(row, "description").to_owned(),
    })
}

fn every(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows = Records::new(graph, ECONOMIC_EVENT).every(scope)?;
    rows.sort_by(|one, other| {
        (field(one, "recorded_at"), field(one, "reference"))
            .cmp(&(field(other, "recorded_at"), field(other, "reference")))
    });
    Ok(rows)
}

/// Writes an event down. `reference` is the Book's own for it; `kind` is one of the kinds held; `day` is when it happened, and
/// `instant` the moment when that is known. `amount` with `currency`, and `resource` with `quantity` and `unit`, are its legs, as its
/// kind allows. `sale` names a sale paid over time it happened under, and `corrects` the reference of an event it corrects.
pub fn record(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let kinds = EventTypeRegistry::bundled();
    let key = text(payload, "kind").trim().to_owned();
    let kind = kinds.kind(&key).map_err(|_| {
        let held: Vec<&str> = kinds.kinds().map(|one| one.key).collect();
        refused(&format!(
            "Say which kind of event this is: {}.",
            held.join(", ")
        ))
    })?;
    let reference = text(payload, "reference").trim().to_owned();
    let day = day_of(payload, "day")?.ok_or_else(|| refused("Say the day it happened."))?;
    let amount = text(payload, "amount").trim().to_owned();
    let currency = text(payload, "currency").trim().to_uppercase();
    let money = match kind.money {
        Leg::Never => {
            if !amount.is_empty() {
                return Err(refused(&format!("{} has no amount of money.", kind.name)));
            }
            None
        }
        // an amount the kind must carry and nobody gave is kept as missing, never as zero
        _ if amount.is_empty() && currency.is_empty() && kind.money == Leg::May => None,
        _ => Some(MonetaryAmount::read(&amount, &currency)),
    };
    let (money_state, money_amount) = match &money {
        None => ("", String::new()),
        Some(MonetaryAmount::Missing) => ("missing", String::new()),
        Some(MonetaryAmount::Invalid(said)) => ("invalid", said.clone()),
        Some(MonetaryAmount::Known { amount, .. }) => ("known", amount.to_every_place()),
    };
    let resource = text(payload, "resource").trim().to_owned();
    let budget = &mut budget();
    let (figure, unit) = if resource.is_empty() {
        (String::new(), String::new())
    } else {
        let figure = text(payload, "quantity").trim().to_owned();
        let unit = text(payload, "unit").trim().to_owned();
        let unit = if unit.is_empty() {
            "each".to_owned()
        } else {
            unit
        };
        quantity_of(&figure, &unit, budget)?;
        (figure, unit)
    };
    let sale = text(payload, "sale").trim().to_owned();
    if !sale.is_empty() && rows_of(graph, scope, &sale)?.is_empty() {
        return Err(refused(&format!(
            "No sale paid over time is numbered {sale}."
        )));
    }
    let held_rows = every(graph, scope)?;
    let corrects = text(payload, "corrects").trim().to_owned();
    if !corrects.is_empty()
        && !held_rows
            .iter()
            .any(|row| field(row, "reference") == corrects)
    {
        return Err(refused(&format!(
            "No event is numbered {corrects} in this Book."
        )));
    }
    let reference = if reference.is_empty() {
        format!("E-{}", held_rows.len() + 1)
    } else {
        reference
    };
    let mut row = json!({
        "reference": reference,
        "kind": key,
        "day": day.to_string(),
        "instant": text(payload, "instant").trim(),
        "counterparty": text(payload, "counterparty").trim(),
        "money": money_state,
        "amount": money_amount,
        "currency": if money.is_some() { currency } else { String::new() },
        "resource": resource,
        "quantity": figure,
        "unit": unit,
        "sale": sale,
        "corrects": corrects,
        "description": text(payload, "description").trim(),
        "recorded_on": today.to_string(),
    });
    let arriving = event_of(scope, &row, budget)?
        .check(&kinds)
        .map_err(mistake)?;
    let held: Vec<EconomicEvent> = held_rows
        .iter()
        .map(|one| event_of(scope, one, budget))
        .collect::<Result<_, _>>()?;
    let admission = admit(&held, &arriving);
    if admission == Admission::Repeat {
        let mut answer = shown(&arriving);
        answer["admission"] = json!("repeat");
        return Ok(answer);
    }
    row["id"] = json!(vimbai_common::ids::service_id());
    row["recorded_at"] = json!(now);
    row["recorded_by"] = json!(scope.user_id);
    Records::new(graph, ECONOMIC_EVENT).create(scope, &row)?;
    let mut answer = shown(&arriving);
    answer["admission"] = json!(if admission == Admission::Conflict {
        "conflict"
    } else {
        "new"
    });
    if admission == Admission::Conflict {
        answer["note"] = json!(format!(
            "Another event is already numbered {}. Both are kept until one is corrected.",
            arriving.id.source()
        ));
    }
    Ok(answer)
}

fn written(quantity: &Quantity, budget: &mut WorkBudget) -> String {
    quantity
        .value()
        .to_decimal(budget)
        .map(|one| {
            let every = one.into_money().to_every_place();
            if every.contains('.') {
                every.trim_end_matches('0').trim_end_matches('.').to_owned()
            } else {
                every
            }
        })
        .unwrap_or_else(|_| {
            format!(
                "{}/{}",
                quantity.value().numerator(),
                quantity.value().denominator()
            )
        })
}

fn shown(event: &EconomicEvent) -> Value {
    let budget = &mut budget();
    let kinds = EventTypeRegistry::bundled();
    let money = match &event.effect.money {
        None => Value::Null,
        Some(MonetaryAmount::Known { amount, currency }) => {
            json!({"amount": amount.to_every_place(), "currency": currency})
        }
        Some(MonetaryAmount::Missing) => json!({"missing": true}),
        Some(MonetaryAmount::Invalid(said)) => json!({"invalid": said}),
    };
    json!({
        "reference": event.id.source(),
        "kind": event.kind,
        "kind_name": kinds.kind(&event.kind).map(|one| one.name).unwrap_or_default(),
        "day": event.occurred.day().to_string(),
        "instant": event.occurred.instant(),
        "recorded_on": event.known.recorded_on.to_string(),
        "counterparty": event.participants.iter().find(|one| one.role == ParticipantRole::Counterparty).map(|one| one.reference.clone()),
        "money": money,
        "resources": event.effect.resources.iter().map(|one| json!({
            "resource": one.resource,
            "quantity": written(&one.quantity, budget),
            "unit": one.quantity.unit().to_string(),
        })).collect::<Vec<_>>(),
        "sale": event.contract.as_ref().map(|one| one.number().to_owned()),
        "corrects": event.corrects.as_ref().map(|one| one.source().to_owned()),
        "description": event.description,
        "posted": false,
    })
}

/// `GET /accounting/economic-events`: the events as known on `known_on` (today when left out), with those a correction replaced listed
/// apart, every order's goods delivered and accepted against it, and the kinds of event to choose from. With `sale`, only that sale's.
pub fn read(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: CivilDate,
) -> Result<Value, StoreError> {
    let known_on = day_of(query, "known_on")?.unwrap_or(today);
    let sale = text(query, "sale").trim().to_owned();
    let budget = &mut budget();
    let all: Vec<EconomicEvent> = every(graph, scope)?
        .iter()
        .map(|row| event_of(scope, row, budget))
        .collect::<Result<_, _>>()?;
    let all: Vec<EconomicEvent> = all
        .into_iter()
        .filter(|one| {
            sale.is_empty()
                || one
                    .contract
                    .as_ref()
                    .is_some_and(|contract| contract.number() == sale)
        })
        .collect();
    let standing = as_known(&all, known_on);
    let replaced: Vec<&EconomicEvent> = all
        .iter()
        .filter(|one| {
            one.known.recorded_on <= known_on
                && !standing.iter().any(|kept| std::ptr::eq(*kept, *one))
        })
        .collect();
    let mut orders = Vec::new();
    for order in standing.iter().filter(|one| one.kind == "order") {
        for leg in &order.effect.resources {
            let under = |kind: &str| -> Vec<&EconomicEvent> {
                standing
                    .iter()
                    .copied()
                    .filter(|one| {
                        one.kind == kind && one.contract.is_some() && one.contract == order.contract
                    })
                    .collect()
            };
            let delivered = fulfilment(order, &under("delivery"), &leg.resource, budget);
            let accepted = fulfilment(order, &under("acceptance"), &leg.resource, budget);
            orders.push(json!({
                "order": order.id.source(),
                "sale": order.contract.as_ref().map(|one| one.number().to_owned()),
                "resource": leg.resource,
                "unit": leg.quantity.unit().to_string(),
                "ordered": written(&leg.quantity, budget),
                "delivered": delivered.as_ref().ok().map(|one| written(&one.done, budget)),
                "accepted": accepted.as_ref().ok().map(|one| written(&one.done, budget)),
                "still_to_deliver": delivered.as_ref().ok().map(|one| written(&one.remaining, budget)),
                "not_determined": ([&delivered, &accepted]).iter().filter_map(|one| one.as_ref().err().map(|error| error.to_string())).collect::<Vec<_>>(),
            }));
        }
    }
    let kinds = EventTypeRegistry::bundled();
    Ok(json!({
        "known_on": known_on.to_string(),
        "events": standing.iter().map(|one| shown(one)).collect::<Vec<_>>(),
        "replaced": replaced.iter().map(|one| shown(one)).collect::<Vec<_>>(),
        "orders": orders,
        "kinds": kinds.kinds().map(|one| json!({
            "kind": one.key,
            "name": one.name,
            "family": one.family.name(),
            "money": format!("{:?}", one.money).to_lowercase(),
            "goods": format!("{:?}", one.resources).to_lowercase(),
        })).collect::<Vec<_>>(),
        "note": "An event says what happened. None of these is posted; the journal is where an event becomes an entry.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::sale_terms;
    use vimbai_store::fake::MemoryGraph;

    const NOW: &str = "2027-01-10T10:00:00Z";

    fn day(text: &str) -> CivilDate {
        read_date(text).expect("a day")
    }

    fn book() -> (MemoryGraph, BookScope) {
        let (graph, scope) = (MemoryGraph::new(), BookScope::new("user-1", "book-1"));
        sale_terms::state(
            &graph,
            &scope,
            &json!({"number": "S-1", "customer": "Chipo Moyo", "description": "widgets", "price": "25", "currency": "USD",
                    "instalments": 1, "first_due": "2027-02-28", "from": "2027-01-01"}),
            day("2027-01-01"),
            NOW,
        )
        .expect("a sale");
        (graph, scope)
    }

    fn record_on(
        graph: &MemoryGraph,
        scope: &BookScope,
        payload: Value,
        on: &str,
    ) -> Result<Value, StoreError> {
        record(graph, scope, &payload, day(on), &format!("{on}T10:00:00Z"))
    }

    #[test]
    fn a_sale_is_recorded_as_events_and_none_is_posted() {
        let (graph, scope) = book();
        let order = json!({"reference": "O-1", "kind": "order", "day": "2027-01-05", "counterparty": "Chipo Moyo", "sale": "S-1",
                           "resource": "widget", "quantity": "10", "unit": "each"});
        assert_eq!(
            record_on(&graph, &scope, order.clone(), "2027-01-05").expect("an order")["admission"],
            json!("new")
        );
        assert_eq!(
            record_on(&graph, &scope, order, "2027-01-05").expect("a repeat")["admission"],
            json!("repeat")
        );
        record_on(&graph, &scope, json!({"reference": "D-1", "kind": "delivery", "day": "2027-01-08", "counterparty": "Chipo Moyo",
            "sale": "S-1", "resource": "widget", "quantity": "7"}), "2027-01-08").expect("a delivery");
        record_on(&graph, &scope, json!({"reference": "A-1", "kind": "acceptance", "day": "2027-01-09", "counterparty": "Chipo Moyo",
            "sale": "S-1", "resource": "widget", "quantity": "6"}), "2027-01-09").expect("an acceptance");
        let read_back =
            read(&graph, &scope, &json!({"sale": "S-1"}), day("2027-01-10")).expect("read");
        assert_eq!(
            read_back["events"].as_array().map(Vec::len),
            Some(3),
            "{read_back}"
        );
        assert!(read_back["events"]
            .as_array()
            .expect("events")
            .iter()
            .all(|one| one["posted"] == json!(false)));
        let order = &read_back["orders"][0];
        assert_eq!(
            (order["delivered"].clone(), order["accepted"].clone()),
            (json!("7"), json!("6")),
            "{order}"
        );
    }

    #[test]
    fn a_correction_recorded_later_leaves_the_earlier_reading_as_it_was() {
        let (graph, scope) = book();
        record_on(&graph, &scope, json!({"reference": "O-1", "kind": "order", "day": "2027-01-05", "counterparty": "Chipo Moyo",
            "sale": "S-1", "resource": "widget", "quantity": "10"}), "2027-01-05").expect("an order");
        record_on(&graph, &scope, json!({"reference": "D-1", "kind": "delivery", "day": "2027-01-08", "counterparty": "Chipo Moyo",
            "sale": "S-1", "resource": "widget", "quantity": "6"}), "2027-01-08").expect("a delivery");
        record_on(&graph, &scope, json!({"reference": "D-1b", "kind": "delivery", "day": "2027-01-08", "counterparty": "Chipo Moyo",
            "sale": "S-1", "resource": "widget", "quantity": "5", "corrects": "D-1"}), "2027-01-20").expect("a correction");
        let then = read(
            &graph,
            &scope,
            &json!({"known_on": "2027-01-15"}),
            day("2027-01-25"),
        )
        .expect("read");
        assert_eq!(then["orders"][0]["still_to_deliver"], json!("4"), "{then}");
        let now = read(&graph, &scope, &json!({}), day("2027-01-25")).expect("read");
        assert_eq!(now["orders"][0]["still_to_deliver"], json!("5"), "{now}");
        assert_eq!(now["replaced"][0]["reference"], json!("D-1"), "{now}");
    }

    #[test]
    fn a_missing_amount_is_kept_as_missing_and_wrong_events_are_refused() {
        let (graph, scope) = book();
        let missing = record_on(
            &graph,
            &scope,
            json!({"reference": "R-1", "kind": "receipt", "day": "2027-01-09",
            "counterparty": "Chipo Moyo", "currency": "USD"}),
            "2027-01-09",
        )
        .expect("a receipt");
        assert_eq!(missing["money"], json!({"missing": true}), "{missing}");
        let rival = record_on(
            &graph,
            &scope,
            json!({"reference": "R-1", "kind": "receipt", "day": "2027-01-09",
            "counterparty": "Chipo Moyo", "amount": "25", "currency": "USD"}),
            "2027-01-10",
        )
        .expect("kept");
        assert_eq!(rival["admission"], json!("conflict"));
        for wrong in [
            json!({"kind": "gift", "day": "2027-01-09"}),
            json!({"kind": "receipt", "day": "2027-01-09", "amount": "25", "currency": "USD"}),
            json!({"kind": "delivery", "day": "2027-01-09", "counterparty": "C", "resource": "widget", "quantity": "2", "amount": "5"}),
            json!({"kind": "delivery", "day": "2027-01-09", "counterparty": "C", "resource": "widget", "quantity": "two"}),
            json!({"kind": "delivery", "day": "2027-01-09", "counterparty": "C", "resource": "widget", "quantity": "2", "unit": "parsec-ish"}),
            json!({"kind": "receipt", "day": "2027-01-09", "counterparty": "C", "amount": "5", "currency": "USD", "sale": "S-9"}),
            json!({"kind": "receipt", "day": "2027-01-09", "counterparty": "C", "amount": "5", "currency": "USD", "corrects": "X-9"}),
            json!({"kind": "receipt", "day": "2027-02-09", "counterparty": "C", "amount": "5", "currency": "USD"}),
        ] {
            assert!(
                record_on(&graph, &scope, wrong.clone(), "2027-01-10").is_err(),
                "{wrong}"
            );
        }
    }
}

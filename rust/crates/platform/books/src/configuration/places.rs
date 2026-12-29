//! The places a Book is in, and which apply to it on a day.
//!
//! A business says where it is incorporated, where it works, where it keeps its data, each with the days it holds. Nothing is
//! guessed from the money it keeps or the language it is written in, and no place is taken for granted: a Book that said nothing is in
//! no place. A place is told by its two letters, as `ZW`, and the days decide which place the letters meant: `RH` before 18 April
//! 1980, `ZW` from then on.

use serde_json::{json, Value};

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_jurisdiction::context::{ContextEntry, ContextKind, JurisdictionContext};
use vimbai_jurisdiction::identity::{CodeScheme, JurisdictionId};
use vimbai_jurisdiction::registry::{bundled, JurisdictionRegistry};
use vimbai_jurisdiction::relationships::predecessors;
use vimbai_jurisdiction::resolution::{
    applicable, find_by_name, resolve_code, CodeQuery, Resolution,
};
use vimbai_jurisdiction::standards::iso_3166::read_alpha2;
use vimbai_jurisdiction::temporal::{EffectivePeriod, TemporalQuery};
use vimbai_jurisdiction::JurisdictionError;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, BOOK_PLACE};

/// More than any real question about one Book needs, so a runaway is stopped and an honest one never is.
const WORK: u64 = 1_000_000;

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost::work(WORK))
}

fn mistake(error: JurisdictionError) -> StoreError {
    match error {
        JurisdictionError::Resource(_) => StoreError::Graph(error.to_string()),
        other => refused(&sentence(&other.to_string())),
    }
}

fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        format!("{}{}.", first.to_uppercase(), letters.as_str())
    })
}

fn day_of(payload: &Value, key: &str) -> Result<Option<CivilDate>, StoreError> {
    let written = text(payload, key);
    let written = written.trim();
    if written.is_empty() {
        return Ok(None);
    }
    read_date(written).map(Some).map_err(|_| {
        refused(&format!(
            "A day reads like 2026-12-28, and {written:?} does not."
        ))
    })
}

fn stated(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows: Vec<Value> = Records::new(graph, BOOK_PLACE)
        .every(scope)?
        .into_iter()
        .filter(|row| field(row, "removed_at").is_empty())
        .collect();
    rows.sort_by_key(|row| row["position"].as_u64());
    Ok(rows)
}

fn entry_of(row: &Value) -> Result<ContextEntry, JurisdictionError> {
    let end = |key: &str| -> Result<Option<CivilDate>, JurisdictionError> {
        match field(row, key) {
            "" => Ok(None),
            written => read_date(written).map(Some).map_err(|_| {
                JurisdictionError::Definition(format!("a stored day {written:?} cannot be read"))
            }),
        }
    };
    Ok(ContextEntry {
        kind: ContextKind::read(field(row, "reason"))?,
        place: JurisdictionId::read(field(row, "place"))?,
        period: EffectivePeriod::new(end("from")?, end("until")?)?,
    })
}

/// Everything the Book has said about where it is. A row that cannot be read is an error, because a place would otherwise go missing.
pub fn context(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<JurisdictionContext, StoreError> {
    let mut context = JurisdictionContext::new();
    for row in stated(graph, scope)? {
        context = context
            .with(entry_of(&row).map_err(|error| StoreError::Graph(error.to_string()))?)
            .map_err(|error| StoreError::Graph(error.to_string()))?;
    }
    Ok(context)
}

pub(crate) fn name_of(
    register: &JurisdictionRegistry,
    place: &JurisdictionId,
    query: TemporalQuery,
) -> Value {
    let named = register
        .in_effect(place, query)
        .ok()
        .flatten()
        .or_else(|| register.latest_known(place, query).ok().flatten());
    named
        .and_then(|one| one.name_on(query.day(), "en"))
        .map_or(Value::Null, |name| json!(name))
}

fn code_of(register: &JurisdictionRegistry, place: &JurisdictionId, query: TemporalQuery) -> Value {
    let revisions = register.revisions(place).unwrap_or_default();
    let on_day = revisions
        .iter()
        .flat_map(|one| one.codes())
        .find(|held| {
            held.period.includes(query.day()) && held.code.scheme().name() == CodeScheme::ALPHA2
        })
        .or_else(|| revisions.iter().flat_map(|one| one.codes()).last());
    on_day.map_or(Value::Null, |held| json!(held.code.value()))
}

/// `from 1980-04-18`, `until 1980-04-18`, or both.
fn in_words(period: EffectivePeriod) -> String {
    match (period.from(), period.until()) {
        (Some(from), Some(until)) => format!("from {from} until {until}"),
        (Some(from), None) => format!("from {from}"),
        (None, Some(until)) => format!("until {until}"),
        (None, None) => "always".to_owned(),
    }
}

/// Which place two letters meant on a day. Anything but one place is refused, with what the letters did mean.
pub(crate) fn place_of_code(
    register: &JurisdictionRegistry,
    code: &str,
    day: CivilDate,
) -> Result<JurisdictionId, StoreError> {
    let code =
        read_alpha2(code).map_err(|_| refused("A place is told by its two letters, like ZW."))?;
    let query = CodeQuery::code(code.value()).in_list(CodeScheme::ALPHA2, None);
    let asked = TemporalQuery::on(day);
    let unknown = || refused(&format!("No place has the letters {}.", code.value()));
    match resolve_code(register, &query, asked).map_err(|_| unknown())? {
        Resolution::Resolved(one) => Ok(one.place),
        Resolution::Unknown => Err(unknown()),
        Resolution::HistoricalOnly(others) => {
            let meant: Vec<String> = others
                .iter()
                .map(|one| {
                    let name = name_of(register, &one.place, asked);
                    format!(
                        "{} ({})",
                        name.as_str().unwrap_or(code.value()),
                        in_words(one.period)
                    )
                })
                .collect();
            Err(refused(&format!(
                "On {day} no place had the letters {}. They were used for {}.",
                code.value(),
                meant.join(" and ")
            )))
        }
        Resolution::Ambiguous(all) => {
            let meant: Vec<String> = all.iter().map(|one| one.place.to_string()).collect();
            Err(refused(&format!(
                "On {day} the letters {} mean more than one place: {}. Name the place instead.",
                code.value(),
                meant.join(", ")
            )))
        }
    }
}

/// The day whose letters are read: the first day, or the last one when only an end is given, or today.
fn first_day(
    from: Option<CivilDate>,
    until: Option<CivilDate>,
    today: CivilDate,
) -> Result<CivilDate, StoreError> {
    match (from, until) {
        (Some(from), _) => Ok(from),
        (None, Some(until)) => until
            .plus_days(-1)
            .map_err(|_| refused("The last day is too early.")),
        (None, None) => Ok(today),
    }
}

/// The Book is in a place for a reason, from a day until a day. Without days, from always and until it says otherwise.
pub fn state(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let reasons: Vec<&str> = ContextKind::ALL.iter().map(|one| one.name()).collect();
    let reason = ContextKind::read(&text(payload, "reason")).map_err(|_| {
        refused(&format!(
            "Say why the Book is in the place: {}.",
            reasons.join(", ")
        ))
    })?;
    let (from, until) = (day_of(payload, "from")?, day_of(payload, "until")?);
    let period = EffectivePeriod::new(from, until).map_err(mistake)?;
    let register = bundled();
    let code = text(payload, "code");
    let named = text(payload, "place");
    let place = match (code.trim(), named.trim()) {
        ("", "") => return Err(refused("Say which place, by its two letters, like ZW.")),
        (code, "") => place_of_code(register, code, first_day(from, until, today)?)?,
        (_, named) => {
            let place = JurisdictionId::read(named).map_err(mistake)?;
            register.revisions(&place).map_err(mistake)?;
            place
        }
    };
    let existed = register
        .revisions(&place)
        .map_err(mistake)?
        .iter()
        .any(|one| one.existence().overlaps(period));
    if !existed {
        let name = name_of(
            register,
            &place,
            TemporalQuery::on(first_day(from, until, today)?),
        );
        return Err(refused(&format!(
            "{} did not exist on any of these days.",
            name.as_str().unwrap_or(&place.to_string())
        )));
    }
    let entry = ContextEntry {
        kind: reason,
        place: place.clone(),
        period,
    };
    context(graph, scope)?.with(entry).map_err(mistake)?;
    let rows = stated(graph, scope)?;
    let end = |day: Option<CivilDate>| day.map_or_else(String::new, |day| day.to_string());
    let row = json!({
        "id": vimbai_common::ids::service_id(),
        "position": rows.len(),
        "reason": reason.name(),
        "place": place.to_string(),
        "code": code.trim().to_ascii_uppercase(),
        "from": end(from),
        "until": end(until),
        "stated_at": now,
        "stated_by": scope.user_id,
    });
    Records::new(graph, BOOK_PLACE).create(scope, &row)
}

/// The Book is no longer in the place from this day on. What was said before stays as it was.
pub fn end(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    payload: &Value,
    now: &str,
) -> Result<Value, StoreError> {
    let rows = Records::new(graph, BOOK_PLACE);
    let held = rows.get(scope, id)?;
    if !field(&held, "removed_at").is_empty() {
        return Err(StoreError::NotFound);
    }
    let Some(on) = day_of(payload, "on")? else {
        return Err(refused(
            "Say the first day the Book is no longer there, like 2027-01-01.",
        ));
    };
    let entry = entry_of(&held).map_err(|error| StoreError::Graph(error.to_string()))?;
    if entry.period.until().is_some() {
        return Err(refused(
            "This place already has a last day. Say it again with the new days instead.",
        ));
    }
    EffectivePeriod::new(entry.period.from(), Some(on)).map_err(mistake)?;
    rows.update(
        scope,
        id,
        &json!({"until": on.to_string(), "ended_at": now, "ended_by": scope.user_id}),
    )
}

/// Said by mistake: the row stays, with who took it away, and is no longer read.
pub fn take_away(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    now: &str,
) -> Result<Value, StoreError> {
    let rows = Records::new(graph, BOOK_PLACE);
    let held = rows.get(scope, id)?;
    if !field(&held, "removed_at").is_empty() {
        return Err(StoreError::NotFound);
    }
    rows.update(
        scope,
        id,
        &json!({"removed_at": now, "removed_by": scope.user_id}),
    )
}

fn holders_json(
    register: &JurisdictionRegistry,
    found: &vimbai_jurisdiction::resolution::PlaceOnDay<'_>,
    query: TemporalQuery,
) -> Value {
    let held: Vec<Value> = found
        .holders
        .iter()
        .map(|holding| {
            let through: Vec<Value> = holding
                .path
                .iter()
                .map(|one| json!({"from": one.from().to_string(), "relationship": one.kind().name(), "to": one.to().to_string(), "source": one.source().as_str()}))
                .collect();
            json!({"place": holding.holder.to_string(), "name": name_of(register, holding.holder, query), "through": through})
        })
        .collect();
    json!(held)
}

/// The places the Book is in on a day, by reason, with what holds each one and what came before it. A place that did not exist on
/// that day is still listed, with `in_effect` false, because the Book named it.
pub fn read(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: CivilDate,
) -> Result<Value, StoreError> {
    let day = day_of(query, "date")?.unwrap_or(today);
    let mut asked = TemporalQuery::on(day);
    if let Some(known) = day_of(query, "as_known_on")? {
        asked = asked.as_known_on(known);
    }
    let register = bundled();
    let context = context(graph, scope)?;
    let reasons = match text(query, "reason").trim() {
        "" => Vec::new(),
        one => vec![ContextKind::read(one).map_err(mistake)?],
    };
    let found = match applicable(register, &context, &reasons, asked, &mut budget()) {
        Ok(found) => found,
        Err(JurisdictionError::MissingContext(_)) => Vec::new(),
        Err(error) => return Err(mistake(error)),
    };
    let rows = stated(graph, scope)?;
    let places: Vec<Value> = found
        .iter()
        .map(|one| {
            let row = rows.iter().find(|row| {
                entry_of(row).is_ok_and(|entry| &entry == one.entry)
            });
            let came_after: Vec<Value> = predecessors(register.relationships(), &one.entry.place, asked)
                .into_iter()
                .map(|link| json!({"place": link.to().to_string(), "name": name_of(register, link.to(), asked), "since": link.period().from().map(|day| day.to_string()), "source": link.source().as_str()}))
                .collect();
            let overlaps: Vec<Value> = one
                .overlaps
                .iter()
                .map(|(place, link)| json!({"place": place.to_string(), "name": name_of(register, place, asked), "source": link.source().as_str()}))
                .collect();
            json!({
                "id": row.map_or(Value::Null, |row| row["id"].clone()),
                "reason": one.entry.kind.name(),
                "place": one.entry.place.to_string(),
                "code": code_of(register, &one.entry.place, asked),
                "name": name_of(register, &one.entry.place, asked),
                "kind": one.definition.or(one.last_known).map(|definition| definition.kind().name()),
                "in_effect": one.definition.is_some(),
                "from": one.entry.period.from().map(|day| day.to_string()),
                "until": one.entry.period.until().map(|day| day.to_string()),
                "held_by": holders_json(register, one, asked),
                "overlaps": overlaps,
                "came_after": came_after,
                "authorities": one.authorities.iter().map(|body| json!({
                    "authority": body.id().to_string(),
                    "name": body.name_on(asked.day(), "en"),
                    "of": body.place().to_string(),
                    "work": body.kinds().iter().map(|kind| kind.name()).collect::<Vec<_>>(),
                    "source": body.source().as_str(),
                })).collect::<Vec<_>>(),
                "claims": one.claims.iter().map(|claim| json!({
                    "claimant": claim.claimant().to_string(),
                    "position": claim.position().name(),
                    "source": claim.source().as_str(),
                })).collect::<Vec<_>>(),
                "source": one.definition.or(one.last_known).map(|definition| definition.source().as_str()),
            })
        })
        .collect();
    let missing: Vec<&str> = reasons
        .iter()
        .filter(|reason| !found.iter().any(|one| one.entry.kind == **reason))
        .map(|reason| reason.name())
        .collect();
    Ok(json!({
        "date": day.to_string(),
        "as_known_on": asked.known_day().map(|day| day.to_string()),
        "register": {"edition": register.edition(), "snapshot": register.snapshot_id().as_str()},
        "places": places,
        "not_stated": missing,
        "note": if rows.is_empty() {
            "This Book has not said where it is. Say where it is incorporated and where it works."
        } else {
            "These are the places the Book named and the places that hold them. Whether a law or a tax applies there is decided by its own rules."
        },
        "stated": rows,
    }))
}

/// Every place there is on a day, with its letters and its name that day.
/// With `name`, only the places called that, or whose name holds it, on that day.
pub fn every_place(query: &Value, today: CivilDate) -> Result<Value, StoreError> {
    let day = day_of(query, "date")?.unwrap_or(today);
    let asked = TemporalQuery::on(day);
    let register = bundled();
    let wanted = text(query, "name");
    let chosen: Vec<&JurisdictionId> = if wanted.trim().is_empty() {
        register.places().collect()
    } else {
        let found = find_by_name(register, &wanted, asked);
        found.exact.into_iter().chain(found.partial).collect()
    };
    let mut places = Vec::new();
    for place in chosen {
        let Some(definition) = register.in_effect(place, asked).map_err(mistake)? else {
            continue;
        };
        places.push(json!({
            "place": place.to_string(),
            "code": code_of(register, place, asked),
            "name": definition.name_on(day, "en"),
            "kind": definition.kind().name(),
        }));
    }
    places.sort_by(|one, other| one["name"].as_str().cmp(&other["name"].as_str()));
    Ok(json!({
        "date": day.to_string(),
        "register": {"edition": register.edition(), "snapshot": register.snapshot_id().as_str()},
        "count": places.len(),
        "places": places,
        "reasons": ContextKind::ALL.iter().map(|one| one.name()).collect::<Vec<_>>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    const NOW: &str = "2026-12-28T10:00:00Z";

    fn day(text: &str) -> CivilDate {
        read_date(text).expect("a day")
    }

    fn book() -> (MemoryGraph, BookScope) {
        (MemoryGraph::new(), BookScope::new("user-1", "book-1"))
    }

    fn places_on(graph: &MemoryGraph, scope: &BookScope, on: &str) -> Vec<String> {
        let answer = read(graph, scope, &json!({"date": on}), day("2026-12-28")).expect("read");
        answer["places"]
            .as_array()
            .expect("places")
            .iter()
            .map(|one| {
                format!(
                    "{} {} {}",
                    one["reason"].as_str().unwrap_or("-"),
                    one["name"].as_str().unwrap_or("-"),
                    one["in_effect"]
                )
            })
            .collect()
    }

    #[test]
    fn a_book_that_said_nothing_is_in_no_place() {
        let (graph, scope) = book();
        let answer = read(&graph, &scope, &json!({}), day("2026-12-28")).expect("read");
        assert_eq!(answer["places"], json!([]));
        assert_eq!(answer["date"], json!("2026-12-28"));
        let asked = read(
            &graph,
            &scope,
            &json!({"reason": "incorporation"}),
            day("2026-12-28"),
        )
        .expect("read");
        assert_eq!(
            asked["not_stated"],
            json!(["incorporation"]),
            "a reason asked and not given is said, not guessed"
        );
    }

    #[test]
    fn letters_mean_the_place_they_meant_on_the_first_day() {
        let (graph, scope) = book();
        let today = day("2026-12-28");
        let old = json!({"reason": "incorporation", "code": "rh", "until": "1980-04-18"});
        state(&graph, &scope, &old, today, NOW).expect("stated");
        let new = json!({"reason": "incorporation", "code": "ZW", "from": "1980-04-18"});
        let held = state(&graph, &scope, &new, today, NOW).expect("stated");
        assert_eq!(held["place"], json!("vimbai/zw"));
        state(
            &graph,
            &scope,
            &json!({"reason": "operations", "code": "ZA"}),
            today,
            NOW,
        )
        .expect("stated");

        assert_eq!(
            places_on(&graph, &scope, "1975-06-01"),
            [
                "incorporation Southern Rhodesia true",
                "operations South Africa true"
            ]
        );
        assert_eq!(
            places_on(&graph, &scope, "2026-12-28"),
            [
                "incorporation Zimbabwe true",
                "operations South Africa true"
            ]
        );
        let answer = read(
            &graph,
            &scope,
            &json!({"date": "2026-12-28", "reason": "incorporation"}),
            today,
        )
        .expect("read");
        assert_eq!(
            answer["places"][0]["came_after"][0]["name"],
            json!("Southern Rhodesia")
        );
        assert_eq!(answer["places"][0]["code"], json!("ZW"));
    }

    #[test]
    fn letters_that_meant_nothing_on_the_day_are_refused_with_what_they_did_mean() {
        let (graph, scope) = book();
        let today = day("2026-12-28");
        let early = json!({"reason": "incorporation", "code": "ZW", "from": "1975-01-01", "until": "1979-01-01"});
        let refused = state(&graph, &scope, &early, today, NOW).expect_err("refused");
        assert!(refused.to_string().contains("Zimbabwe"), "{refused}");
        assert!(state(
            &graph,
            &scope,
            &json!({"reason": "incorporation", "code": "QQ"}),
            today,
            NOW
        )
        .is_err());
        assert!(state(
            &graph,
            &scope,
            &json!({"reason": "incorporation", "code": "ZWE"}),
            today,
            NOW
        )
        .is_err());
        assert!(state(
            &graph,
            &scope,
            &json!({"reason": "somewhere", "code": "ZW"}),
            today,
            NOW
        )
        .is_err());
        assert!(state(
            &graph,
            &scope,
            &json!({"reason": "incorporation"}),
            today,
            NOW
        )
        .is_err());
        assert_eq!(
            places_on(&graph, &scope, "2026-12-28"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_place_said_twice_for_the_same_days_is_refused_and_a_place_can_end() {
        let (graph, scope) = book();
        let today = day("2026-12-28");
        let zw = json!({"reason": "operations", "code": "ZW", "from": "2020-01-01"});
        let held = state(&graph, &scope, &zw, today, NOW).expect("stated");
        assert!(state(&graph, &scope, &zw, today, NOW).is_err());
        let id = held["id"].as_str().expect("an id");
        end(&graph, &scope, id, &json!({"on": "2027-01-01"}), NOW).expect("ended");
        assert_eq!(
            places_on(&graph, &scope, "2026-12-31"),
            ["operations Zimbabwe true"]
        );
        assert_eq!(
            places_on(&graph, &scope, "2027-01-01"),
            Vec::<String>::new()
        );
        assert!(
            end(&graph, &scope, id, &json!({"on": "2027-02-01"}), NOW).is_err(),
            "a last day is said once"
        );
        assert!(state(
            &graph,
            &scope,
            &json!({"reason": "operations", "code": "ZW", "from": "2027-01-01"}),
            today,
            NOW
        )
        .is_ok());
        take_away(&graph, &scope, id, NOW).expect("taken away");
        assert_eq!(
            places_on(&graph, &scope, "2026-12-31"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn one_book_does_not_see_where_another_is() {
        let graph = MemoryGraph::new();
        let (mine, theirs) = (
            BookScope::new("user-1", "book-1"),
            BookScope::new("user-2", "book-2"),
        );
        state(
            &graph,
            &mine,
            &json!({"reason": "incorporation", "code": "ZW"}),
            day("2026-12-28"),
            NOW,
        )
        .expect("stated");
        assert_eq!(
            places_on(&graph, &theirs, "2026-12-28"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_list_of_places_follows_the_day() {
        let then = every_place(&json!({"date": "1975-06-01"}), day("2026-12-28")).expect("places");
        let now = every_place(&json!({}), day("2026-12-28")).expect("places");
        let has = |answer: &Value, name: &str| {
            answer["places"]
                .as_array()
                .expect("places")
                .iter()
                .any(|one| one["name"] == json!(name))
        };
        assert!(has(&then, "Southern Rhodesia") && !has(&then, "Zimbabwe"));
        assert!(has(&now, "Zimbabwe") && !has(&now, "Southern Rhodesia"));
        assert!(has(&now, "Eswatini") && has(&then, "Swaziland"));
        let found = every_place(&json!({"name": "guinea"}), day("2026-12-28")).expect("places");
        assert_eq!(
            found["places"].as_array().expect("places").len(),
            4,
            "{found}"
        );
        assert!(has(&found, "Guinea") && !has(&found, "Zimbabwe"));
    }
}

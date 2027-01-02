//! The accounting standard a Book reports under, from a day, and the edition named on a report.
//!
//! The Book says which standard it follows, such as the IFRS for SMEs Accounting Standard, or names its own basis, such as a cash
//! basis it describes itself. Nothing is chosen for it: a Book that said nothing names no standard on its reports. The edition on a
//! report is the one that applies to the financial year the report falls in, unless the Book said it applies a later edition early.
//! A later edition already issued is shown as coming; it is never used before its day.

use serde_json::{json, Value};

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_standards::definitions::Standard;
use vimbai_standards::editions::StandardEdition;
use vimbai_standards::identity::{EditionId, StandardId};
use vimbai_standards::licensing::{citation, DistributionRights};
use vimbai_standards::registry::StandardsRegistry;
use vimbai_standards::StandardsError;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, BOOK_STANDARD};

use crate::configuration::financial_year::financial_years;

fn mistake(error: StandardsError) -> StoreError {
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

fn stored_day(row: &Value, key: &str) -> Option<CivilDate> {
    read_date(field(row, key)).ok()
}

fn holds(row: &Value, day: CivilDate) -> bool {
    stored_day(row, "from").is_none_or(|from| from <= day)
        && stored_day(row, "until").is_none_or(|until| day < until)
}

fn stated(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows: Vec<Value> = Records::new(graph, BOOK_STANDARD)
        .every(scope)?
        .into_iter()
        .filter(|row| field(row, "removed_at").is_empty())
        .collect();
    rows.sort_by(|one, other| field(one, "from").cmp(field(other, "from")));
    Ok(rows)
}

/// The register with the Book's own basis in it, when the row names one.
fn register_for(row: &Value) -> Result<(StandardsRegistry, StandardId), StoreError> {
    let bundled = StandardsRegistry::bundled();
    let id = StandardId::read(field(row, "standard")).map_err(mistake)?;
    if !id.is_book_own() {
        return Ok((bundled, id));
    }
    let own = Standard::new(
        id.clone(),
        field(row, "title"),
        None,
        DistributionRights::TextPermitted,
    )
    .map_err(mistake)?;
    let from = stored_day(row, "from")
        .ok_or_else(|| StoreError::Graph("a Book's own basis has no first day".into()))?;
    let edition = StandardEdition::new(
        EditionId::new(id.clone(), field(row, "edition")).map_err(mistake)?,
        None,
        from,
        "the Book's own words",
    )
    .map_err(mistake)?;
    Ok((bundled.with_own(own, vec![edition]).map_err(mistake)?, id))
}

/// From a day, the Book reports under a standard the register holds (`standard`, with `edition` when it applies a later edition
/// early), or under its own basis (`own_title` and `own_edition`). Any earlier statement ends that day.
pub fn state(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let from = day_of(payload, "from")?.unwrap_or(today);
    let own_title = text(payload, "own_title").trim().to_owned();
    let mut row = if own_title.is_empty() {
        let id = StandardId::read(text(payload, "standard").trim()).map_err(|_| {
            refused("Name the standard you report under, such as ifrs/ifrs-for-smes, or describe your own basis with own_title.")
        })?;
        let held = StandardsRegistry::bundled();
        held.standard(&id).map_err(mistake)?;
        let edition = text(payload, "edition").trim().to_owned();
        if !edition.is_empty() {
            held.find_edition(&EditionId::new(id.clone(), &edition).map_err(mistake)?)
                .map_err(mistake)?;
        }
        json!({"standard": id.to_string(), "title": "", "edition": edition})
    } else {
        let own_edition = text(payload, "own_edition").trim().to_owned();
        if own_edition.is_empty() {
            return Err(refused(
                "Say which version of your own basis this is, such as 1 or 2027.",
            ));
        }
        let key: String = own_title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        if key.is_empty() {
            return Err(refused("Give your own basis a name in letters or digits."));
        }
        json!({"standard": format!("book/{key}"), "title": own_title, "edition": own_edition})
    };
    row["id"] = json!(vimbai_common::ids::service_id());
    row["from"] = json!(from.to_string());
    row["until"] = json!("");
    row["stated_at"] = json!(now);
    row["stated_by"] = json!(scope.user_id);
    register_for(&row)?;
    let rows = Records::new(graph, BOOK_STANDARD);
    for earlier in stated(graph, scope)? {
        if stored_day(&earlier, "from").is_some_and(|start| start >= from) {
            rows.update(
                scope,
                field(&earlier, "id"),
                &json!({"removed_at": now, "removed_by": scope.user_id}),
            )?;
        } else if stored_day(&earlier, "until").is_none_or(|until| until > from) {
            rows.update(
                scope,
                field(&earlier, "id"),
                &json!({"until": from.to_string()}),
            )?;
        }
    }
    rows.create(scope, &row)
}

/// The standard and edition a report of the Book on a day is prepared under, or that none was stated.
pub fn prepared_under(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    day: CivilDate,
) -> Result<Value, StoreError> {
    let Some(row) = stated(graph, scope)?
        .into_iter()
        .find(|row| holds(row, day))
    else {
        return Ok(json!({
            "stated": false,
            "date": day.to_string(),
            "note": "This Book has not said which accounting standard it reports under.",
        }));
    };
    let (held, id) = register_for(&row)?;
    let standard = held.standard(&id).map_err(mistake)?;
    let year_start = financial_years(graph, scope)?
        .year_on(day)
        .map(|year| year.days().first())
        .map_err(|_| StoreError::Graph("the financial year of this day cannot be read".into()))?;
    let issuer = standard
        .issuer
        .as_ref()
        .map(|one| held.body(one).map(|body| body.name.clone()))
        .transpose()
        .map_err(mistake)?;
    let early = field(&row, "edition");
    let (edition, early_applied, later) = if !id.is_book_own() && !early.is_empty() {
        let named = held
            .find_edition(&EditionId::new(id.clone(), early).map_err(mistake)?)
            .map_err(mistake)?;
        let applicable = held.applicable(&id, year_start, day).ok();
        let early_applied = applicable
            .as_ref()
            .is_none_or(|one| one.edition.applies_from < named.applies_from);
        (named, early_applied, Vec::new())
    } else {
        match held.applicable(&id, year_start, day) {
            Ok(choice) => (choice.edition, false, choice.published_not_yet_applicable),
            Err(error) => {
                return Ok(json!({
                    "stated": true,
                    "date": day.to_string(),
                    "standard": id.to_string(),
                    "title": standard.title,
                    "issuer": issuer,
                    "edition": Value::Null,
                    "note": mistake(error).to_string(),
                }))
            }
        }
    };
    let cited = citation(standard, issuer.as_deref(), edition);
    Ok(json!({
        "stated": true,
        "date": day.to_string(),
        "year_starts": year_start.to_string(),
        "standard": id.to_string(),
        "title": cited.title,
        "issuer": cited.issuer,
        "edition": cited.edition,
        "applies_from": cited.applies_from,
        "applied_early": early_applied,
        "source": edition.source,
        "coming": later.iter().map(|one| json!({"edition": one.id.label(), "applies_from": one.applies_from.to_string()})).collect::<Vec<_>>(),
        "own_basis": id.is_book_own(),
        "words": if id.is_book_own() {
            format!("Prepared under {}, version {}.", cited.title, cited.edition)
        } else {
            format!(
                "Prepared under the {} ({} edition){}.",
                cited.title,
                cited.edition,
                issuer.map(|one| format!(", issued by the {one}")).unwrap_or_default()
            )
        },
    }))
}

/// `GET /accounting/reporting-standard`: what a report on a day is prepared under, and every standard the register holds to choose
/// from.
pub fn read(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: CivilDate,
) -> Result<Value, StoreError> {
    let day = day_of(query, "date")?.unwrap_or(today);
    let mut answer = prepared_under(graph, scope, day)?;
    let held = StandardsRegistry::bundled();
    answer["standards"] = json!(held
        .standards()
        .map(|one| json!({
            "standard": one.id.to_string(),
            "title": one.title,
            "editions": held.editions_of(&one.id).map(|edition| json!({
                "edition": edition.id.label(),
                "applies_from": edition.applies_from.to_string(),
                "source": edition.source,
            })).collect::<Vec<_>>(),
        }))
        .collect::<Vec<_>>());
    answer["register"] = json!(held.edition());
    Ok(answer)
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

    #[test]
    fn a_book_that_said_nothing_names_no_standard() {
        let (graph, scope) = book();
        let answer = prepared_under(&graph, &scope, day("2026-06-30")).expect("an answer");
        assert_eq!(answer["stated"], json!(false));
    }

    #[test]
    fn a_report_names_the_edition_of_its_year_and_the_one_coming() {
        let (graph, scope) = book();
        state(
            &graph,
            &scope,
            &json!({"standard": "ifrs/ifrs-for-smes", "from": "2020-01-01"}),
            day("2026-12-29"),
            NOW,
        )
        .expect("stated");
        let this_year = prepared_under(&graph, &scope, day("2026-06-30")).expect("an answer");
        assert_eq!(this_year["edition"], json!("2015"));
        assert_eq!(this_year["coming"][0]["edition"], json!("2025"));
        assert_eq!(
            this_year["words"],
            json!("Prepared under the IFRS for SMEs Accounting Standard (2015 edition), issued by the International Accounting Standards Board.")
        );
        let next_year = prepared_under(&graph, &scope, day("2027-03-31")).expect("an answer");
        assert_eq!(next_year["edition"], json!("2025"));
        assert_eq!(next_year["applied_early"], json!(false));
    }

    #[test]
    fn a_later_edition_applied_early_is_said_to_be_early() {
        let (graph, scope) = book();
        state(
            &graph,
            &scope,
            &json!({"standard": "ifrs/ifrs-for-smes", "edition": "2025", "from": "2026-01-01"}),
            day("2026-12-29"),
            NOW,
        )
        .expect("stated");
        let answer = prepared_under(&graph, &scope, day("2026-06-30")).expect("an answer");
        assert_eq!(
            (answer["edition"].clone(), answer["applied_early"].clone()),
            (json!("2025"), json!(true))
        );
    }

    #[test]
    fn a_book_may_name_its_own_basis_and_a_change_leaves_earlier_days_as_they_were() {
        let (graph, scope) = book();
        state(
            &graph,
            &scope,
            &json!({"own_title": "Our cash basis", "own_edition": "1", "from": "2025-01-01"}),
            day("2026-12-29"),
            NOW,
        )
        .expect("stated");
        state(
            &graph,
            &scope,
            &json!({"standard": "ifrs/ifrs-for-smes", "from": "2026-01-01"}),
            day("2026-12-29"),
            NOW,
        )
        .expect("stated");
        let before = prepared_under(&graph, &scope, day("2025-06-30")).expect("an answer");
        assert_eq!(
            before["words"],
            json!("Prepared under Our cash basis, version 1.")
        );
        let after = prepared_under(&graph, &scope, day("2026-06-30")).expect("an answer");
        assert_eq!(after["edition"], json!("2015"));
    }

    #[test]
    fn a_standard_or_edition_not_held_is_refused() {
        let (graph, scope) = book();
        for payload in [
            json!({"standard": "ifrs/full"}),
            json!({"standard": "ifrs/ifrs-for-smes", "edition": "2031"}),
            json!({"standard": "IFRS"}),
            json!({"own_title": "Our basis"}),
        ] {
            assert!(
                state(&graph, &scope, &payload, day("2026-12-29"), NOW).is_err(),
                "{payload}"
            );
        }
    }
}

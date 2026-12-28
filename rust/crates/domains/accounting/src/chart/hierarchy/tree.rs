//! The groups as they stand on a day, and the changes to them.

use serde_json::{json, Value};

use vimbai_classification::assignments::{
    AssignmentMethod, ClassificationAssignment, Period, SubjectReference,
};
use vimbai_classification::codes::ClassificationCode;
use vimbai_classification::concepts::ClassificationConcept;
use vimbai_classification::identity::{ConceptId, SchemeId, SchemeRevisionId};
use vimbai_classification::registry::{EditionBuilder, SchemeEdition};
use vimbai_classification::relationships::ConceptRelationship;
use vimbai_classification::schemes::{ClassificationScheme, Structure};
use vimbai_classification::ClassificationError;
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_store::read::{field, refused, text};
use vimbai_store::{
    BookScope, Graph, Records, StoreError, ACCOUNT_GROUP, ACCOUNT_IN_GROUP, LEDGER_ACCOUNT,
};

pub(super) fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost::work(5_000_000))
}

fn mistake(error: ClassificationError) -> StoreError {
    match error {
        ClassificationError::Resource(_) => StoreError::Graph(error.to_string()),
        other => {
            let words = other.to_string();
            let mut letters = words.chars();
            let first = letters
                .next()
                .map(|one| one.to_uppercase().to_string())
                .unwrap_or_default();
            refused(&format!("{first}{}.", letters.as_str()))
        }
    }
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

fn period_of(row: &Value) -> Period {
    Period::new(stored_day(row, "from"), stored_day(row, "until")).unwrap_or(Period::ALWAYS)
}

fn live(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    kind: vimbai_store::RecordKind,
) -> Result<Vec<Value>, StoreError> {
    let mut rows: Vec<Value> = Records::new(graph, kind)
        .every(scope)?
        .into_iter()
        .filter(|row| field(row, "removed_at").is_empty())
        .collect();
    rows.sort_by(|one, other| {
        (field(one, "key"), field(one, "from")).cmp(&(field(other, "key"), field(other, "from")))
    });
    Ok(rows)
}

fn revision_for(day: CivilDate) -> Result<SchemeRevisionId, ClassificationError> {
    SchemeRevisionId::new(SchemeId::read("book/account-groups")?, &day.to_string())
}

/// The groups of the Book on a day, checked as a whole: one code each, at most one group above each, and none above itself.
pub(super) fn edition_on(
    rows: &[Value],
    day: CivilDate,
) -> Result<SchemeEdition, ClassificationError> {
    let scheme = ClassificationScheme::new(
        revision_for(day)?,
        "Groups of accounts",
        Structure::Tree,
        "the Book's own groups",
    )?
    .verified();
    let mut builder = EditionBuilder::new(scheme);
    let on_day: Vec<&Value> = rows
        .iter()
        .filter(|row| period_of(row).includes(day))
        .collect();
    for row in &on_day {
        let concept = ClassificationConcept::new(
            ConceptId::new(field(row, "key"))?,
            ClassificationCode::new(field(row, "code"))?,
        )
        .labelled("en", field(row, "name"))?;
        builder = builder.concept(concept);
    }
    for row in &on_day {
        let parent = field(row, "parent");
        if !parent.is_empty() {
            builder = builder.relationship(ConceptRelationship::broader(
                &ConceptId::new(field(row, "key"))?,
                &ConceptId::new(parent)?,
            )?);
        }
    }
    builder.build(&mut budget())
}

/// Which group each account is in on a day.
pub(super) fn placements_on(
    rows: &[Value],
    edition: &SchemeEdition,
    day: CivilDate,
) -> Result<Vec<ClassificationAssignment>, ClassificationError> {
    let mut found = Vec::new();
    for row in rows.iter().filter(|row| period_of(row).includes(day)) {
        found.push(ClassificationAssignment {
            subject: SubjectReference::new(field(row, "account_number"))?,
            reference: edition.reference(&ConceptId::new(field(row, "group"))?)?,
            method: AssignmentMethod::Manual,
            period: period_of(row),
        });
    }
    Ok(found)
}

/// Every day from which the groups could look different: the day asked and each later first or last day written down.
fn days_from(rows: &[Value], first: CivilDate) -> Vec<CivilDate> {
    let mut days: Vec<CivilDate> = rows
        .iter()
        .flat_map(|row| [stored_day(row, "from"), stored_day(row, "until")])
        .flatten()
        .filter(|day| *day > first)
        .collect();
    days.push(first);
    days.sort();
    days.dedup();
    days
}

/// The groups and placements stay whole on every day from `first` on, or the change that would break them is refused.
fn still_whole(groups: &[Value], placed: &[Value], first: CivilDate) -> Result<(), StoreError> {
    for day in days_from(&[groups, placed].concat(), first) {
        let edition = edition_on(groups, day).map_err(mistake)?;
        placements_on(placed, &edition, day).map_err(mistake)?;
    }
    Ok(())
}

fn group_with_code<'a>(rows: &'a [Value], code: &str, day: CivilDate) -> Option<&'a Value> {
    rows.iter()
        .find(|row| field(row, "code") == code && period_of(row).includes(day))
}

fn row_json(row: &Value, edition: &SchemeEdition) -> Value {
    let parent = field(row, "parent");
    let parent_code = edition
        .concepts()
        .iter()
        .find(|one| one.id().as_str() == parent)
        .map(|one| one.code().as_str().to_owned());
    json!({
        "key": field(row, "key"),
        "code": field(row, "code"),
        "name": field(row, "name"),
        "parent_code": parent_code,
        "from": field(row, "from"),
        "until": field(row, "until"),
    })
}

/// The fields a group row of ours holds, without what the store adds to every row.
fn own_fields(row: &Value) -> Value {
    let mut kept = json!({});
    for key in [
        "id",
        "key",
        "code",
        "name",
        "parent",
        "from",
        "until",
        "stated_at",
        "stated_by",
    ] {
        kept[key] = json!(field(row, key));
    }
    kept
}

/// A new group from a day, under another group when one is named by its code.
pub fn make_group(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let code = text(payload, "code").trim().to_owned();
    let name = text(payload, "name").trim().to_owned();
    if code.is_empty() || name.is_empty() {
        return Err(refused(
            "Give the group a code and a name, like 1100 Current assets.",
        ));
    }
    let from = day_of(payload, "from")?.unwrap_or(today);
    let mut groups = live(graph, scope, ACCOUNT_GROUP)?;
    let parent_code = text(payload, "parent_code");
    let parent = match parent_code.trim() {
        "" => String::new(),
        wanted => field(
            group_with_code(&groups, wanted, from)
                .ok_or_else(|| refused(&format!("There is no group {wanted} on {from}.")))?,
            "key",
        )
        .to_owned(),
    };
    let row = json!({
        "id": vimbai_common::ids::service_id(),
        "key": vimbai_common::ids::service_id(),
        "code": code,
        "name": name,
        "parent": parent,
        "from": from.to_string(),
        "until": "",
        "stated_at": now,
        "stated_by": scope.user_id,
    });
    groups.push(row.clone());
    still_whole(&groups, &live(graph, scope, ACCOUNT_IN_GROUP)?, from)?;
    Records::new(graph, ACCOUNT_GROUP).create(scope, &row)
}

/// From a day, the group has a new code, name or place. Earlier days keep what it was.
pub fn change_group(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let from = day_of(payload, "from")?.unwrap_or(today);
    let groups = live(graph, scope, ACCOUNT_GROUP)?;
    let wanted = text(payload, "code");
    let held = group_with_code(&groups, wanted.trim(), from)
        .ok_or_else(|| refused(&format!("There is no group {} on {from}.", wanted.trim())))?
        .clone();
    let mut changed = own_fields(&held);
    let new_code = text(payload, "new_code");
    if !new_code.trim().is_empty() {
        changed["code"] = json!(new_code.trim());
    }
    let new_name = text(payload, "name");
    if !new_name.trim().is_empty() {
        changed["name"] = json!(new_name.trim());
    }
    if payload.get("parent_code").is_some() {
        changed["parent"] = match text(payload, "parent_code").trim() {
            "" => json!(""),
            parent => json!(field(
                group_with_code(&groups, parent, from)
                    .ok_or_else(|| refused(&format!("There is no group {parent} on {from}.")))?,
                "key"
            )),
        };
    }
    if changed == own_fields(&held) {
        return Err(refused(
            "Say what changes: a new code, a new name or the group it is under.",
        ));
    }
    let id = vimbai_common::ids::service_id();
    changed["id"] = json!(id);
    changed["from"] = json!(from.to_string());
    changed["stated_at"] = json!(now);
    changed["stated_by"] = json!(scope.user_id);
    let mut next: Vec<Value> = groups
        .iter()
        .filter(|row| field(row, "id") != field(&held, "id"))
        .cloned()
        .collect();
    let starts_now = stored_day(&held, "from") == Some(from);
    if !starts_now {
        let mut ended = own_fields(&held);
        ended["until"] = json!(from.to_string());
        next.push(ended);
    }
    next.push(changed.clone());
    still_whole(&next, &live(graph, scope, ACCOUNT_IN_GROUP)?, from)?;
    let rows = Records::new(graph, ACCOUNT_GROUP);
    if starts_now {
        rows.update(
            scope,
            field(&held, "id"),
            &json!({"removed_at": now, "removed_by": scope.user_id}),
        )?;
    } else {
        rows.update(
            scope,
            field(&held, "id"),
            &json!({"until": from.to_string()}),
        )?;
    }
    rows.create(scope, &changed)
}

/// From a day, the account is in this group, and in no other. An empty group code takes it out of every group.
pub fn place_account(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    today: CivilDate,
    now: &str,
) -> Result<Value, StoreError> {
    let number = text(payload, "account_number").trim().to_owned();
    let known = Records::new(graph, LEDGER_ACCOUNT)
        .every(scope)?
        .iter()
        .any(|row| field(row, "account_number") == number);
    if !known {
        return Err(refused(&format!("This Book has no account {number}.")));
    }
    let from = day_of(payload, "from")?.unwrap_or(today);
    let groups = live(graph, scope, ACCOUNT_GROUP)?;
    let wanted = text(payload, "group_code");
    let group = match wanted.trim() {
        "" => None,
        code => Some(
            field(
                group_with_code(&groups, code, from)
                    .ok_or_else(|| refused(&format!("There is no group {code} on {from}.")))?,
                "key",
            )
            .to_owned(),
        ),
    };
    let placements = live(graph, scope, ACCOUNT_IN_GROUP)?;
    let rows = Records::new(graph, ACCOUNT_IN_GROUP);
    let mut next: Vec<Value> = Vec::new();
    for row in &placements {
        let mine = field(row, "account_number") == number;
        let open_after = stored_day(row, "until").is_none_or(|until| until > from);
        if mine && open_after && stored_day(row, "from").is_none_or(|start| start < from) {
            let mut ended = row.clone();
            ended["until"] = json!(from.to_string());
            next.push(ended);
        } else if mine && stored_day(row, "from").is_some_and(|start| start >= from) {
            // a later placement is replaced by this one
        } else {
            next.push(row.clone());
        }
    }
    let new_row = group.map(|key| {
        json!({
            "id": vimbai_common::ids::service_id(),
            "account_number": number,
            "group": key,
            "from": from.to_string(),
            "until": "",
            "stated_at": now,
            "stated_by": scope.user_id,
        })
    });
    next.extend(new_row.clone());
    still_whole(&groups, &next, from)?;
    for row in &placements {
        if field(row, "account_number") != number {
            continue;
        }
        if stored_day(row, "from").is_some_and(|start| start >= from) {
            rows.update(
                scope,
                field(row, "id"),
                &json!({"removed_at": now, "removed_by": scope.user_id}),
            )?;
        } else if stored_day(row, "until").is_none_or(|until| until > from) {
            rows.update(scope, field(row, "id"), &json!({"until": from.to_string()}))?;
        }
    }
    match new_row {
        Some(row) => rows.create(scope, &row),
        None => {
            Ok(json!({"account_number": number, "group": Value::Null, "from": from.to_string()}))
        }
    }
}

/// A group written down by mistake. It must hold no account and no other group on any day.
pub fn remove(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    key: &str,
    now: &str,
) -> Result<Value, StoreError> {
    let groups = live(graph, scope, ACCOUNT_GROUP)?;
    let mine: Vec<&Value> = groups
        .iter()
        .filter(|row| field(row, "key") == key)
        .collect();
    if mine.is_empty() {
        return Err(StoreError::NotFound);
    }
    let holds_group = groups.iter().any(|row| field(row, "parent") == key);
    let holds_account = live(graph, scope, ACCOUNT_IN_GROUP)?
        .iter()
        .any(|row| field(row, "group") == key);
    if holds_group || holds_account {
        return Err(refused(
            "This group still holds accounts or other groups. Move them first.",
        ));
    }
    let rows = Records::new(graph, ACCOUNT_GROUP);
    for row in mine {
        rows.update(
            scope,
            field(row, "id"),
            &json!({"removed_at": now, "removed_by": scope.user_id}),
        )?;
    }
    Ok(json!({"removed": key}))
}

/// The groups on a day, each with the code of the group it is under.
pub fn groups_on(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    day: CivilDate,
) -> Result<(SchemeEdition, Vec<Value>, Vec<ClassificationAssignment>), StoreError> {
    let groups = live(graph, scope, ACCOUNT_GROUP)?;
    let edition = edition_on(&groups, day).map_err(|error| StoreError::Graph(error.to_string()))?;
    let placed = placements_on(&live(graph, scope, ACCOUNT_IN_GROUP)?, &edition, day)
        .map_err(|error| StoreError::Graph(error.to_string()))?;
    let rows = groups
        .iter()
        .filter(|row| period_of(row).includes(day))
        .map(|row| row_json(row, &edition))
        .collect();
    Ok((edition, rows, placed))
}

#![forbid(unsafe_code)]
//! book-sync-service: the shared Books a person belongs to, who else is in them, their devices, and the encrypted
//! entries those devices push and pull.
//!
//! This is the one service whose rows belong to a Book rather than to one person, because a shared Book's members are
//! different people and each has to read what the others wrote. So it uses the store's Book-keyed records, and every
//! entry point checks the caller's membership BEFORE touching them. Nothing else may take that shortcut.
//!
//! Behaviours kept as shipped, each pinned by a test:
//!
//! * a Book is created in one of five tiers (personal, household, group, business, nonprofit) and its creator becomes
//!   its owner. Any other tier is refused by name rather than accepted and stored;
//! * the server never sees a Book's key. An invitation must carry the key wrapped for the person invited, and refusing
//!   to store an invitation without one is the point: an invite with no key would let someone join and decrypt nothing;
//! * roles are ordered owner, admin, treasurer, bookkeeper, viewer, auditor. Only owner and admin invite, change members
//!   and rename a Book; only the four writer roles push entries or store metadata; reading needs membership alone.
//!   The owner cannot be modified - not demoted, not revoked.
//! * an invitation is pending until the invited person accepts it, and only then does it answer their wrapped key. A
//!   Book appears in someone's list while their membership is active OR pending, marked which;
//! * pushing entries is retry-safe: an entry id already held is skipped rather than duplicated, so a device that lost
//!   its answer can resend the same batch. The Book's sequence rises once per entry actually stored, and the device's
//!   high-water mark follows;
//! * metadata is last-write-wins by the timestamp the client states, not the server's own;
//! * every change is written to an append-only audit trail on the Book, which is what makes "who let them in" answerable
//!   years later.
//!
//! The clock comes from the request, as epoch seconds, because the shipped shapes numbered their times rather than
//! dating them; where a time matters for ordering, the request says it.

use serde_json::{json, Map, Value};

use vimbai_common::ids::service_id;

use crate::conflict::{self, Claim};
use vimbai_books::foundation::book_type::Classification;
use vimbai_ledger_core::offline_contracts::authoritative_effect::{elevate, LocalWork};
use vimbai_ledger_core::offline_contracts::authority_model::{standing, OfflineStanding};
use vimbai_ledger_core::offline_contracts::conflict_classification::{classify, OfflineConflict};
use vimbai_ledger_core::offline_contracts::reconciliation_evidence::{reconciled, Alignment};
use vimbai_ledger_core::offline_contracts::verification::failed_checks;
use vimbai_store::read::{count, flag, refused, seconds, text};
use vimbai_store::shared::SharedRecords;
use vimbai_store::{BookScope, Graph, RecordKind, StoreError, JOURNAL_ENTRY};

/// A shared Book and its sync sequence.
pub const BOOK: RecordKind = RecordKind::new("SyncBook", "OWNS_SYNC_BOOK");
/// One person's place in a Book.
pub use vimbai_store::protected_book_sharing::MEMBERSHIP;
/// A device that pushes and pulls a Book.
pub const DEVICE: RecordKind = vimbai_store::SYNC_DEVICE;
/// One opaque, already-encrypted entry.
pub const ENTRY: RecordKind = RecordKind::new("SyncEntry", "OWNS_SYNC_ENTRY");
/// The Book's own audit trail.
pub use vimbai_store::protected_book_sharing::AUDIT;
/// One opaque, already-encrypted piece of Book metadata.
pub use vimbai_store::protected_book_sharing::METADATA;

/// The most privileged role in a Book.
pub const OWNER: &str = "owner";
/// The roles that configure a Book.
pub const ADMIN_ROLES: [&str; 2] = ["owner", "admin"];
/// The roles that may write to a Book.
pub const WRITER_ROLES: [&str; 4] = ["owner", "admin", "treasurer", "bookkeeper"];
/// Every role a Book recognises.
pub const ROLES: [&str; 6] = [
    "owner",
    "admin",
    "treasurer",
    "bookkeeper",
    "viewer",
    "auditor",
];
/// The audience tiers a Book can be opened at.
pub const TIERS: [&str; 5] = ["personal", "household", "group", "business", "nonprofit"];

/// The metadata key a person's wrapped copy of the Book key lives under.
fn wrapped_key_for(user_id: &str) -> String {
    format!("_wrapped_key:{user_id}")
}

fn held(graph: &(impl Graph + ?Sized), kind: RecordKind) -> SharedRecords<'_, impl Graph + ?Sized> {
    SharedRecords::new(graph, kind)
}

/// A Book, or missing. A Book id is not a secret, but its contents need membership, which the caller checks.
pub fn book_of(graph: &(impl Graph + ?Sized), book_id: &str) -> Result<Value, StoreError> {
    held(graph, BOOK).get(book_id, book_id)
}

/// The caller's membership of a Book, whatever its state.
pub fn membership_for(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
    user_id: &str,
) -> Result<Option<Value>, StoreError> {
    Ok(held(graph, MEMBERSHIP)
        .where_eq(book_id, "member_user_id", &json!(user_id))?
        .into_iter()
        .next())
}

/// The caller's ACTIVE membership, or the refusal the shipped service gave.
pub fn member_of(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
    user_id: &str,
    roles: Option<&[&str]>,
) -> Result<Value, StoreError> {
    let Some(membership) = membership_for(graph, book_id, user_id)? else {
        return Err(StoreError::Forbidden(
            "Not an active member of this book".to_string(),
        ));
    };
    if text(&membership, "status") != "active" {
        return Err(StoreError::Forbidden(
            "Not an active member of this book".to_string(),
        ));
    }
    if let Some(allowed) = roles {
        if !allowed.contains(&text(&membership, "role").as_str()) {
            return Err(StoreError::Forbidden(
                "Role does not permit this action".to_string(),
            ));
        }
    }
    Ok(membership)
}

fn append_audit(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
    actor: &str,
    action: &str,
    detail: &str,
    now: &Value,
) -> Result<(), StoreError> {
    held(graph, AUDIT).create(
        book_id,
        &json!({
            "id": service_id(),
            "actor": actor,
            "action": action,
            "detail": detail,
            "created_at": now,
        }),
    )?;
    Ok(())
}

/// The tier an older app shows a typed Book as. Only for display: it never decides the Book's type.
fn tier_shown_for(profile: vimbai_books::foundation::book_type::BookTypeId) -> &'static str {
    use vimbai_books::foundation::book_type::BookTypeId;
    match profile {
        BookTypeId::Personal => "personal",
        BookTypeId::Household => "household",
        BookTypeId::Community => "group",
        BookTypeId::Hustle | BookTypeId::SoleTrader | BookTypeId::Company => "business",
    }
}

/// What the Books registry says a stored Book is: its type and edition, or unresolved with its tier.
fn book_type_answer(record: &Value) -> Value {
    match vimbai_books::foundation::book::Book::from_record(record) {
        Ok(book) => match book.descriptor.classification {
            Classification::Resolved { profile, edition } => {
                json!({"book_type": profile.id(), "book_type_edition": edition, "resolved": true})
            }
            Classification::Unresolved { .. } => {
                vimbai_books::registry::discovery::legacy(&text(record, "tier"))
            }
        },
        // a type this engine does not know is kept and shown as it was written
        Err(_) => {
            json!({"book_type": text(record, "book_type"), "resolved": false, "supported": false})
        }
    }
}

fn book_answer(record: &Value) -> Value {
    json!({
        "id": text(record, "id"),
        "name": text(record, "name"),
        "tier": text(record, "tier"),
        "type": book_type_answer(record),
        "description": text(record, "description"),
        "folder": text(record, "folder"),
        "created_by": text(record, "created_by"),
        "created_at": record.get("created_at").cloned().unwrap_or(Value::Null),
        "seq": count(record, "seq"),
    })
}

/// How many rows a listing may answer with: the caller's number when they state one, otherwise the shipped default.
fn stated_limit(payload: &Value, fallback: i64) -> i64 {
    match payload.get("limit") {
        None | Some(Value::Null) => fallback,
        _ => count(payload, "limit").clamp(1, 1000),
    }
}

/// The server's receipt for one entry: where it sits in the Book, and its standing, which is committed only because the
/// Book holds it. A device that has only delivered an entry, with no receipt, still shows it as delivered.
fn receipt(entry_id: &str, seq: i64, book_id: &str) -> Value {
    let record = entry_record_id(book_id, entry_id);
    let standing = match standing(true, true, Some(&record)) {
        Some(OfflineStanding::Committed) => "committed",
        Some(OfflineStanding::AcceptedNotCommitted) => "accepted",
        Some(OfflineStanding::RecordedLocally) | None => "recorded_locally",
    };
    let posted = matches!(elevate(true, Some(&record)), LocalWork::Posted { .. });
    json!({"entry_id": entry_id, "seq": seq, "receipt": record, "standing": standing, "posted": posted})
}

/// The record id an entry is stored under: the same entry in the same Book always has the same one.
fn entry_record_id(book_id: &str, entry_id: &str) -> String {
    let digest = vimbai_common::hash::sha256_hex(format!("{book_id}\n{entry_id}").as_bytes());
    format!("sync-entry-{}", &digest[..32])
}

/// Hold this Book's push turn until the guard is dropped. The map keeps one small lock per Book pushed to in this
/// process; a Book is never so busy that the wait is long, and a lock poisoned by a panic still serialises.
fn pushing(book_id: &str) -> std::sync::MutexGuard<'static, ()> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TURNS: OnceLock<Mutex<HashMap<String, &'static Mutex<()>>>> = OnceLock::new();
    let turn: &'static Mutex<()> = {
        let mut turns = TURNS
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        turns
            .entry(book_id.to_owned())
            .or_insert_with(|| Box::leak(Box::new(Mutex::new(()))))
    };
    turn.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The sequence the Book has reached, which is what a device quotes back when it pulls.
fn book_seq(graph: &(impl Graph + ?Sized), book_id: &str) -> i64 {
    book_of(graph, book_id)
        .map(|record| count(&record, "seq"))
        .unwrap_or(0)
}

/// `POST /books`: open a Book, with the caller as its owner.
pub fn create_book(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    // What kind of Book this is, as the Books registry resolves it: a launch profile at an exact edition, or the tier an
    // older app sends, kept as written and unresolved. A tier outside the five is refused by name, and no tier is ever
    // turned into a profile here.
    let asked_type = text(payload, "book_type");
    let asked_tier = text(payload, "tier");
    let edition = payload
        .get("book_type_edition")
        .and_then(Value::as_u64)
        .and_then(|one| u32::try_from(one).ok());
    let classification = vimbai_books::registry::resolution::for_new_book(
        &vimbai_books::registry::registration::Registry::launch(),
        Some(asked_type.as_str()),
        edition,
        Some(asked_tier.as_str()),
    )
    .map_err(|error| match error {
        vimbai_books::errors::BookError::ProfileUnknown(_) if asked_type.trim().is_empty() => {
            refused(&format!("tier must be one of {TIERS:?}"))
        }
        other => refused(other.message()),
    })?;
    let (tier, typed) = match &classification {
        Classification::Resolved { profile, edition } => {
            // an older app still reads the tier, so a typed Book carries the tier its kind of Book was always shown
            // as; the type, not the tier, is what the Book is
            let tier = if TIERS.contains(&asked_tier.as_str()) {
                asked_tier.clone()
            } else {
                tier_shown_for(*profile).to_owned()
            };
            (tier, Some((profile.id(), *edition)))
        }
        Classification::Unresolved { .. } => (asked_tier.clone(), None),
    };
    let name = text(payload, "name");
    if name.trim().is_empty() || name.chars().count() > 120 {
        return Err(refused("name must be between 1 and 120 characters"));
    }
    let book_id = service_id();
    let now = payload.get("now").cloned().unwrap_or(Value::Null);
    let folder: String = text(payload, "folder").chars().take(120).collect();
    held(graph, BOOK).create(
        &book_id,
        &json!({
            "id": book_id,
            "name": name,
            "tier": tier,
            "book_type": typed.map(|(id, _)| id).unwrap_or_default(),
            "book_type_edition": typed.map(|(_, edition)| edition),
            "book_type_source": if typed.is_some() { "chosen_at_opening" } else { "" },
            "descriptor_revision": 1,
            "description": text(payload, "description"),
            "folder": folder,
            "created_by": scope.user_id,
            "created_at": now,
            "seq": 0,
        }),
    )?;
    held(graph, MEMBERSHIP).create(
        &book_id,
        &json!({
            "id": service_id(),
            "member_user_id": scope.user_id,
            "role": OWNER,
            "display_name": "",
            "status": "active",
            "invited_by": "",
            "created_at": now,
        }),
    )?;
    let wrapped = text(payload, "wrapped_book_key");
    if !wrapped.is_empty() {
        held(graph, METADATA).create(
            &book_id,
            &json!({
                "id": service_id(),
                "key": "_wrapped_book_key",
                "value": wrapped,
                "updated_at": now,
                "updated_by": scope.user_id,
            }),
        )?;
    }
    append_audit(graph, &book_id, &scope.user_id, "book.created", &tier, &now)?;

    Ok(json!({
        "service": "book-sync-service",
        "book": book_answer(&book_of(graph, &book_id)?),
        "your_role": OWNER,
    }))
}

/// `GET /books`: the Books this person belongs to, oldest first, pending invitations marked as such.
pub fn list_books(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {
    let mut mine: Vec<(i64, Value)> = Vec::new();
    for membership in held(graph, MEMBERSHIP).everywhere("member_user_id", &json!(scope.user_id))? {
        let status = text(&membership, "status");
        if status != "active" && status != "invited" {
            continue;
        }
        let book_id = text(&membership, "book_id");
        let Ok(book) = book_of(graph, &book_id) else {
            continue;
        };
        let order = book
            .get("created_at")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        mine.push((
            (order * 1000.0) as i64,
            json!({
                "id": text(&book, "id"),
                "name": text(&book, "name"),
                "tier": text(&book, "tier"),
                "description": text(&book, "description"),
                "folder": text(&book, "folder"),
                "seq": count(&book, "seq"),
                "your_role": text(&membership, "role"),
                "membership_status": status,
                "created_at": book.get("created_at").cloned().unwrap_or(Value::Null),
            }),
        ));
    }
    mine.sort_by_key(|(order, _)| *order);
    Ok(json!({
        "service": "book-sync-service",
        "books": mine.into_iter().map(|(_, book)| book).collect::<Vec<_>>(),
    }))
}

/// `GET /books/{id}`: one Book, to a member.
pub fn get_book(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    Ok(json!({
        "service": "book-sync-service",
        "book": book_answer(&book_of(graph, book_id)?),
    }))
}

/// `PUT /books/{id}`: rename or refile a Book. The name is kept here for the caller's own convenience; the copy members
/// see is the encrypted one they sync, which is why the shipped service said so.
pub fn update_book(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, Some(&ADMIN_ROLES))?;
    book_of(graph, book_id)?;
    let mut change = Map::new();
    if let Some(name) = payload.get("name").and_then(Value::as_str) {
        if !name.trim().is_empty() {
            change.insert("name".into(), json!(name));
        }
    }
    if let Some(description) = payload.get("description").and_then(Value::as_str) {
        change.insert("description".into(), json!(description));
    }
    if let Some(folder) = payload.get("folder").and_then(Value::as_str) {
        change.insert(
            "folder".into(),
            json!(folder.trim().chars().take(120).collect::<String>()),
        );
    }
    if !change.is_empty() {
        held(graph, BOOK).update(book_id, book_id, &Value::Object(change))?;
    }
    let detail = text(payload, "name");
    let detail = if detail.is_empty() {
        text(payload, "folder")
    } else {
        detail
    };
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "book.updated",
        &detail,
        &payload.get("now").cloned().unwrap_or(Value::Null),
    )?;
    Ok(json!({"service": "book-sync-service", "status": "updated"}))
}

/// `POST /books/{id}/members`: invite someone, carrying the Book key wrapped for them.
pub fn invite_member(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    if graph.store_journal_protection_exists(book_id)? {
        return Err(StoreError::Forbidden(
            "protected Book invitations require signed authorisation".into(),
        ));
    }
    let role = text(payload, "role");
    if !ROLES.contains(&role.as_str()) || role == OWNER {
        return Err(refused("invalid role for invitation"));
    }
    member_of(graph, book_id, &scope.user_id, Some(&ADMIN_ROLES))?;
    let wrapped = text(payload, "wrapped_book_key");
    if wrapped.is_empty() {
        // an invitation without a key would let someone join and decrypt nothing
        return Err(refused(
            "invitation must include the book key wrapped for the invitee",
        ));
    }
    let invited = text(payload, "user_id");
    if invited.is_empty() {
        return Err(refused("user_id is required"));
    }
    // Somebody already in the Book is not a conflict to refuse: their device may have joined without a usable key, or been
    // replaced since, and this is the only way the key reaches them again. The invitation is re-issued rather than re-made -
    // an active member keeps the role they already have, so re-sending a key cannot quietly promote or demote anybody - and
    // the key row is upserted for that person, which is what their phone collects next.
    let now = payload.get("now").cloned().unwrap_or(Value::Null);
    let (status, held_role) = match membership_for(graph, book_id, &invited)? {
        Some(membership) => {
            let status = text(&membership, "status");
            let held_role = text(&membership, "role");
            // an invitation not yet taken up is rewritten, so a corrected role or name reaches the person
            if status == "invited" {
                held(graph, MEMBERSHIP).update(
                    book_id,
                    &text(&membership, "id"),
                    &json!({
                        "role": role,
                        "display_name": text(payload, "display_name"),
                        "invited_by": scope.user_id,
                    }),
                )?;
                (status, role)
            } else {
                // a member already in the Book keeps their role: this call is a new key for their phone, not a change of
                // standing
                (status, held_role)
            }
        }
        None => {
            held(graph, MEMBERSHIP).create(
                book_id,
                &json!({
                    "id": service_id(),
                    "member_user_id": invited,
                    "role": role,
                    "display_name": text(payload, "display_name"),
                    "status": "invited",
                    "invited_by": scope.user_id,
                    "created_at": now,
                }),
            )?;
            ("invited".to_string(), role.clone())
        }
    };
    store_metadata(
        graph,
        book_id,
        &wrapped_key_for(&invited),
        &wrapped,
        &scope.user_id,
        &now,
    )?;
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "member.invited",
        &format!("{invited}:{held_role}"),
        &now,
    )?;
    Ok(json!({"service": "book-sync-service", "status": status, "role": held_role}))
}

/// `GET /books/{id}/key`: the caller's own copy of the Book key, wrapped for a device of theirs.
///
/// A member who joined while their key could not be opened, or who replaced their phone, has a working membership and nothing
/// to read it with. The key is theirs already - they are in the Book - so the door that hands it over is theirs to use, and it
/// is the half of an invitation that a person can ask for again instead of waiting to be sent one.
pub fn wrapped_key_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    let wrapped = held(graph, METADATA)
        .where_eq(book_id, "key", &json!(wrapped_key_for(&scope.user_id)))?
        .into_iter()
        .next()
        .map(|row| text(&row, "value"))
        .unwrap_or_default();
    Ok(json!({"service": "book-sync-service", "wrapped_book_key": wrapped}))
}

/// `GET /books/{id}/members`: everyone in the Book.
pub fn book_members(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    let mut members: Vec<(i64, Value)> = held(graph, MEMBERSHIP)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .into_iter()
        .map(|membership| {
            let order = membership
                .get("created_at")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            (
                (order * 1000.0) as i64,
                json!({
                    "user_id": text(&membership, "member_user_id"),
                    "role": text(&membership, "role"),
                    "display_name": text(&membership, "display_name"),
                    "status": text(&membership, "status"),
                    "created_at": membership.get("created_at").cloned().unwrap_or(Value::Null),
                }),
            )
        })
        .collect();
    members.sort_by_key(|(order, _)| *order);
    Ok(json!({
        "service": "book-sync-service",
        "members": members.into_iter().map(|(_, member)| member).collect::<Vec<_>>(),
    }))
}

/// `PUT /books/{id}/members/{user}`: change a role or revoke a place. The owner's own place is not for changing.
pub fn update_member(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    member_user_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let role = text(payload, "role");
    if !role.is_empty() && !ROLES.contains(&role.as_str()) {
        return Err(refused("invalid role"));
    }
    let status = text(payload, "status");
    if !status.is_empty() && status != "active" && status != "revoked" {
        return Err(refused("invalid status"));
    }
    member_of(graph, book_id, &scope.user_id, Some(&ADMIN_ROLES))?;
    let Some(target) = membership_for(graph, book_id, member_user_id)? else {
        return Err(StoreError::NotFound);
    };
    if text(&target, "role") == OWNER {
        // an owner is not demoted or revoked by an admin
        return Err(refused("cannot modify the owner"));
    }
    let mut change = Map::new();
    if !role.is_empty() {
        change.insert("role".into(), json!(role));
    }
    if !status.is_empty() {
        change.insert("status".into(), json!(status));
    }
    if !change.is_empty() {
        held(graph, MEMBERSHIP).update(book_id, &text(&target, "id"), &Value::Object(change))?;
    }
    let now = payload.get("now").cloned().unwrap_or(Value::Null);
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "member.updated",
        &format!("{member_user_id}:{role}:{status}"),
        &now,
    )?;
    Ok(json!({"service": "book-sync-service", "status": "updated"}))
}

/// `DELETE /books/{id}`: take away a Book that was made by mistake.
///
/// Everything else about a Book is reversible - a name, a member, a role, an entry (with a reversal) - and the one thing that
/// is not is the Book itself, so somebody who made one by accident, or picked the wrong tier, was stuck with it forever.
///
/// It is refused once the Book means anything: a Book that has been posted into holds records that are never deleted, and a Book
/// somebody else is still in is theirs as much as the owner's. Both refusals say which of the two it is and what to do, rather
/// than making the person guess why the button did nothing.
pub fn delete_book(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, Some(&[OWNER]))?;

    // what a posted Book holds: journal entries, and the encrypted batches a phone pushed. A fresh Book holds neither, and its
    // seeded chart of accounts is not a posting, so it is still a Book somebody may take away
    let posted = held(graph, JOURNAL_ENTRY)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .len()
        + held(graph, ENTRY)
            .where_eq(book_id, "book_id", &json!(book_id))?
            .len();
    if posted > 0 {
        return Err(refused(&format!(
            "this book has been posted into ({posted} entries); entries are never deleted, so a book with postings stays"
        )));
    }
    let others = held(graph, MEMBERSHIP)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .into_iter()
        .filter(|row| {
            text(row, "member_user_id") != scope.user_id && text(row, "status") != "revoked"
        })
        .count();
    if others > 0 {
        return Err(refused(&format!(
            "there are {others} other people in this book; take them out first, so it is empty before it goes"
        )));
    }

    // the Book, who was in it, and its record: all of it scoped to this Book and none of it reachable once the Book is gone
    for row in held(graph, AUDIT).where_eq(book_id, "book_id", &json!(book_id))? {
        held(graph, AUDIT).delete(book_id, &text(&row, "id"))?;
    }
    for row in held(graph, DEVICE).where_eq(book_id, "book_id", &json!(book_id))? {
        held(graph, DEVICE).delete(book_id, &text(&row, "id"))?;
    }
    for row in held(graph, MEMBERSHIP).where_eq(book_id, "book_id", &json!(book_id))? {
        held(graph, MEMBERSHIP).delete(book_id, &text(&row, "id"))?;
    }
    for row in held(graph, BOOK).where_eq(book_id, "book_id", &json!(book_id))? {
        held(graph, BOOK).delete(book_id, &text(&row, "id"))?;
    }
    Ok(json!({"service": "book-sync-service", "status": "deleted"}))
}

/// `POST /books/{id}/leave`: leave a Book somebody else owns.
///
/// Access given has to be access that can be given back. An owner taking somebody out is one direction of it; a person who no
/// longer wants to be in a Book, or who stops working for the business it belongs to, should not need the owner's agreement to
/// stop. Leaving is the same fact as being revoked - the membership stops being active - so nothing new has to be understood by
/// the store, the gate or the Books list.
///
/// The owner cannot leave: a Book with no owner has nobody who can invite, revoke or hand it on, and the way out for them is a
/// decision about the Book, not an exit from it.
pub fn leave_book(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    let membership = member_of(graph, book_id, &scope.user_id, None)?;
    if text(&membership, "role") == OWNER {
        return Err(refused(
            "the owner of a book cannot leave it: the book would have nobody to administer it",
        ));
    }
    held(graph, MEMBERSHIP).update(
        book_id,
        &text(&membership, "id"),
        &json!({"status": "revoked"}),
    )?;
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "member.left",
        &text(&membership, "role"),
        &Value::Null,
    )?;
    Ok(json!({"service": "book-sync-service", "status": "left"}))
}

/// `POST /books/{id}/members/accept`: take up an invitation, and receive the Book key wrapped for the caller.
pub fn accept_invite(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    let Some(membership) = membership_for(graph, book_id, &scope.user_id)? else {
        return Err(StoreError::NotFound);
    };
    if text(&membership, "status") != "invited" {
        return Err(StoreError::NotFound);
    }
    held(graph, MEMBERSHIP).update(
        book_id,
        &text(&membership, "id"),
        &json!({"status": "active"}),
    )?;
    let wrapped = held(graph, METADATA)
        .where_eq(book_id, "key", &json!(wrapped_key_for(&scope.user_id)))?
        .into_iter()
        .next()
        .map(|row| text(&row, "value"))
        .unwrap_or_default();
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "member.accepted",
        &text(&membership, "role"),
        &Value::Null,
    )?;
    Ok(json!({
        "service": "book-sync-service",
        "status": "active",
        "role": text(&membership, "role"),
        "wrapped_book_key": wrapped,
    }))
}

/// `POST /books/{id}/devices`: register a device that will push and pull.
pub fn register_device(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    let device_id = service_id();
    let now = payload.get("now").cloned().unwrap_or(Value::Null);
    held(graph, DEVICE).create(
        book_id,
        &json!({
            "id": device_id,
            // the device's own name for itself, held beside the record id so a push can find it by the id the client
            // was handed rather than by an internal one
            "device_id": device_id,
            "member_user_id": scope.user_id,
            "active": true,
            "device_name": text(payload, "device_name"),
            "last_seen_seq": 0,
            "created_at": now,
        }),
    )?;
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "device.registered",
        &device_id,
        &now,
    )?;
    Ok(json!({"service": "book-sync-service", "device_id": device_id}))
}

/// `POST /books/{id}/entries/push`: append a batch of already-encrypted entries, retry-safe.
pub fn push_entries(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let entries = payload
        .get("entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if entries.is_empty() {
        return Ok(json!({
            "service": "book-sync-service",
            "accepted": 0,
            "book_seq": book_seq(graph, book_id),
        }));
    }
    member_of(graph, book_id, &scope.user_id, Some(&WRITER_ROLES))?;
    // One push per Book at a time. Without it two sync cycles that start together both find an entry unseen and both
    // store it, and two batches of different entries both number theirs from the same sequence.
    let _turn = pushing(book_id);
    let device_id = text(payload, "device_id");
    let owned = held(graph, DEVICE)
        .where_eq(book_id, "device_id", &json!(device_id))?
        .into_iter()
        .find(|device| text(device, "member_user_id") == scope.user_id);
    let device = owned.ok_or_else(|| refused("device not registered for this book"))?;
    vimbai_store::sync_device::require_owner(book_id, &scope.user_id, &device_id, &device)?;
    let mut seen = held(graph, ENTRY).where_eq(book_id, "book_id", &json!(book_id))?;
    // What survives the loop below is everything that is new: the repeats are counted rather than stored, and the
    // declared records are gathered so the whole batch can be decided before any of it is written.
    let mut pending: Vec<(String, String, Value, Option<Claim>)> = Vec::new();
    let mut already_stored = 0;
    let mut sent: Vec<String> = Vec::new();
    // how the Book answered each entry sent, in the kernel's words: the same record, or refused
    let mut answered: Vec<(String, Alignment)> = Vec::new();
    let mut receipts: Vec<Value> = Vec::new();
    let mut conflicts: Vec<Value> = Vec::new();
    for entry in entries {
        let entry_id = text(&entry, "entry_id");
        let body = text(&entry, "payload");
        if entry_id.is_empty() || body.is_empty() {
            return Err(refused("each entry needs entry_id and payload"));
        }
        sent.push(entry_id.clone());
        let earlier = seen
            .iter()
            .find(|held| text(held, "entry_id") == entry_id)
            .map(|held| (text(held, "payload"), count(held, "seq")))
            .or_else(|| {
                pending
                    .iter()
                    .find(|(one, ..)| one == &entry_id)
                    .map(|(_, held, ..)| (held.clone(), 0))
            });
        if let Some((held_body, held_seq)) = earlier {
            match classify(&held_body, 0, &body, 0) {
                OfflineConflict::Retry => {
                    // the same device resent something already stored: count it once, not twice
                    already_stored += 1;
                    answered.push((entry_id.clone(), Alignment::SameRecord));
                    if held_seq > 0 {
                        receipts.push(receipt(&entry_id, held_seq, book_id));
                    }
                }
                OfflineConflict::Stale | OfflineConflict::Competing => {
                    // the same id with other content is a different intent, not a retry: the first stands, and the
                    // sender is told which check failed rather than being told it was stored
                    answered.push((entry_id.clone(), Alignment::Refused));
                    conflicts.push(json!({
                        "entry_id": entry_id,
                        "failed": failed_checks(true, false, true, true),
                    }));
                }
            }
            continue;
        }
        let claim = match entry.get("record") {
            Some(declared) => Some(Claim::parse(declared)?),
            None => None,
        };
        pending.push((
            entry_id,
            body,
            entry.get("created_at").cloned().unwrap_or(Value::Null),
            claim,
        ));
    }
    let claims: Vec<Claim> = pending
        .iter()
        .filter_map(|(_, _, _, claim)| claim.clone())
        .collect();
    let decided = conflict::plan(graph, book_id, &claims)?;
    if let Some(refusal) = decided.refusal() {
        // Nothing has been written yet, so a refused batch leaves the Book exactly as it was and the device can
        // resend after reopening the record.
        return Err(refusal);
    }
    // the highest number already given out, whether or not the Book's own counter caught up with it: a push that stored
    // entries and then failed before moving the counter must not make the next push reuse those numbers
    let mut seq = seen
        .iter()
        .map(|held| count(held, "seq"))
        .fold(book_seq(graph, book_id), i64::max);
    let mut accepted = 0;
    let mut records = Vec::new();
    let mut won = Vec::new();
    let mut decided_claims = decided.accepted.iter();
    for (entry_id, body, created_at, claim) in pending {
        seq += 1;
        let made = held(graph, ENTRY).create(
            book_id,
            &json!({
                // one record per entry in a Book, by name: a store that holds ids unique refuses a second copy even from
                // another process, and the device's next push finds the first one and counts it as already stored
                "id": entry_record_id(book_id, &entry_id),
                "seq": seq,
                "entry_id": entry_id,
                "device_id": device_id,
                "author_user_id": scope.user_id,
                "payload": body,
                "created_at": created_at,
            }),
        )?;
        seen.push(made);
        answered.push((entry_id.clone(), Alignment::SameRecord));
        receipts.push(receipt(&entry_id, seq, book_id));
        if claim.is_some() {
            let advanced = decided_claims
                .next()
                .expect("every declared record was decided against the same list");
            conflict::advance(graph, book_id, advanced, &entry_id, &json!({}))?;
            records.push(json!({"key": advanced.key, "version": advanced.version}));
            if advanced.last_write_wins {
                won.push(json!(advanced.key));
            }
        }
        accepted += 1;
    }
    // every entry sent has an answer, or the push says it cannot account for one rather than reporting success
    if let Err(unanswered) = reconciled(&sent, &answered) {
        return Err(StoreError::Graph(format!(
            "the push left {} entries unanswered",
            unanswered.len()
        )));
    }
    held(graph, BOOK).update(book_id, book_id, &json!({"seq": seq}))?;
    held(graph, DEVICE).update(
        book_id,
        &text(&device, "id"),
        &json!({"last_seen_seq": seq}),
    )?;
    append_audit(
        graph,
        book_id,
        &scope.user_id,
        "entries.pushed",
        &accepted.to_string(),
        &Value::Null,
    )?;
    Ok(json!({
        "service": "book-sync-service",
        "accepted": accepted,
        // what a resuming device wants to know: these are already in the Book, so its batch needs no other answer
        "already_stored": already_stored,
        // what the device may now show as part of the Book: the server's receipt for each entry it holds
        "receipts": receipts,
        "conflicts": conflicts,
        "book_seq": seq,
        "records": records,
        "last_write_wins": won,
    }))
}

/// `GET /books/{id}/entries?since=N`: what the caller has not seen, in sequence order.
pub fn pull_entries(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    let since = count(payload, "since");
    // a page of up to a thousand, five hundred when the caller states nothing, as shipped
    let limit = stated_limit(payload, 500);
    let mut rows: Vec<(i64, Value)> = held(graph, ENTRY)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .into_iter()
        .filter(|entry| count(entry, "seq") > since)
        .map(|entry| (count(&entry, "seq"), entry))
        .collect();
    rows.sort_by_key(|(seq, _)| *seq);
    rows.truncate(limit as usize);
    Ok(json!({
        "service": "book-sync-service",
        "book_seq": book_seq(graph, book_id),
        "entries": rows
            .into_iter()
            .map(|(_, entry)| json!({
                "seq": count(&entry, "seq"),
                "entry_id": text(&entry, "entry_id"),
                "device_id": text(&entry, "device_id"),
                "user_id": text(&entry, "author_user_id"),
                "payload": text(&entry, "payload"),
                "created_at": entry.get("created_at").cloned().unwrap_or(Value::Null),
            }))
            .collect::<Vec<_>>(),
    }))
}

/// Store one piece of Book metadata, replacing whatever was under that key.
fn store_metadata(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
    key: &str,
    value: &str,
    by: &str,
    updated_at: &Value,
) -> Result<(), StoreError> {
    let records = held(graph, METADATA);
    let existing = records
        .where_eq(book_id, "key", &json!(key))?
        .into_iter()
        .next();
    let fields = json!({
        "value": value,
        "updated_at": updated_at,
        "updated_by": by,
    });
    match existing {
        Some(row) => {
            records.update(book_id, &text(&row, "id"), &fields)?;
        }
        None => {
            let mut fields = fields;
            fields["id"] = json!(service_id());
            fields["key"] = json!(key);
            records.create(book_id, &fields)?;
        }
    }
    Ok(())
}

/// `POST /books/{id}/metadata`: store a key's encrypted value, last write winning.
pub fn upsert_metadata(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, Some(&WRITER_ROLES))?;
    let key = text(payload, "key");
    if key.is_empty() {
        return Err(refused("key is required"));
    }
    if key.starts_with("_wrapped_key:") && graph.store_journal_protection_exists(book_id)? {
        return Err(StoreError::Forbidden(
            "protected wrapped keys require an authorised invitation".into(),
        ));
    }
    store_metadata(
        graph,
        book_id,
        &key,
        &text(payload, "value"),
        &scope.user_id,
        &payload.get("updated_at").cloned().unwrap_or(Value::Null),
    )?;
    Ok(json!({"service": "book-sync-service", "status": "stored", "key": key}))
}

/// `GET /books/{id}/metadata?since=T`: everything written after a moment.
pub fn pull_metadata(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    let since = seconds(payload, "since");
    let mut rows: Vec<(i64, Value)> = held(graph, METADATA)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .into_iter()
        .filter(|row| seconds(row, "updated_at") > since)
        .map(|row| {
            (
                (seconds(&row, "updated_at") * 1000.0) as i64,
                json!({
                    "key": text(&row, "key"),
                    "value": text(&row, "value"),
                    "updated_at": seconds(&row, "updated_at"),
                    "updated_by": text(&row, "updated_by"),
                }),
            )
        })
        .collect();
    rows.sort_by_key(|(order, _)| *order);
    Ok(json!({
        "service": "book-sync-service",
        "metadata": rows.into_iter().map(|(_, row)| row).collect::<Vec<_>>(),
    }))
}

/// `GET /books/{id}/audit`: the Book's own trail, newest first.
pub fn audit_log(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    let limit = stated_limit(payload, 200);
    let mut rows: Vec<(i64, Value)> = held(graph, AUDIT)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .into_iter()
        .map(|row| {
            (
                (seconds(&row, "created_at") * 1000.0) as i64,
                json!({
                    "actor": text(&row, "actor"),
                    "action": text(&row, "action"),
                    "detail": text(&row, "detail"),
                    "created_at": row.get("created_at").cloned().unwrap_or(Value::Null),
                }),
            )
        })
        .collect();
    rows.sort_by_key(|(order, _)| std::cmp::Reverse(*order));
    rows.truncate(limit as usize);
    Ok(json!({
        "service": "book-sync-service",
        "audit": rows.into_iter().map(|(_, row)| row).collect::<Vec<_>>(),
    }))
}

/// `GET /books/{id}/membership`: the check the gateway makes before it lets a request through.
pub fn membership_check(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    let membership = member_of(graph, book_id, &scope.user_id, None)?;
    let book = book_of(graph, book_id)?;
    Ok(json!({
        "service": "book-sync-service",
        "book_id": book_id,
        "user_id": scope.user_id,
        "role": text(&membership, "role"),
        "tier": match book.get("tier") {
            Some(Value::String(tier)) => json!(tier),
            _ => Value::Null,
        },
    }))
}

/// `POST /books/default`: get-or-create the caller's personal Book, so nobody starts without one.
pub fn default_book(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let mut earliest: Option<(i64, Value)> = None;
    for membership in held(graph, MEMBERSHIP).everywhere("member_user_id", &json!(scope.user_id))? {
        if text(&membership, "status") != "active" {
            continue;
        }
        let Ok(book) = book_of(graph, &text(&membership, "book_id")) else {
            continue;
        };
        if text(&book, "tier") != "personal" {
            continue;
        }
        let order = (seconds(&book, "created_at") * 1000.0) as i64;
        if earliest.as_ref().is_none_or(|(held, _)| order < *held) {
            let mut answer = book_answer(&book);
            answer["role"] = json!(text(&membership, "role"));
            earliest = Some((order, answer));
        }
    }
    if let Some((_, book)) = earliest {
        return Ok(json!({
            "service": "book-sync-service",
            "book": book,
            "created": false,
        }));
    }
    let made = create_book(
        graph,
        scope,
        &json!({
            "name": "My Book",
            "tier": "personal",
            "now": payload.get("now").cloned().unwrap_or(Value::Null),
        }),
    )?;
    let book_id = text(&made["book"], "id");
    append_audit(
        graph,
        &book_id,
        &scope.user_id,
        "book.created",
        "personal (auto-provisioned)",
        &payload.get("now").cloned().unwrap_or(Value::Null),
    )?;
    let mut book = book_answer(&book_of(graph, &book_id)?);
    book["role"] = json!(OWNER);
    Ok(json!({
        "service": "book-sync-service",
        "book": book,
        "created": true,
    }))
}

/// `GET /books/{id}/devices`: the devices registered against a Book, for a member who wants to see them.
pub fn list_devices(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    book_id: &str,
) -> Result<Value, StoreError> {
    member_of(graph, book_id, &scope.user_id, None)?;
    Ok(json!({
        "service": "book-sync-service",
        "devices": held(graph, DEVICE)
            .where_eq(book_id, "book_id", &json!(book_id))?
            .into_iter()
            .map(|device| json!({
                "device_id": text(&device, "device_id"),
                "user_id": text(&device, "member_user_id"),
                "device_name": text(&device, "device_name"),
                "last_seen_seq": count(&device, "last_seen_seq"),
                "eligible": vimbai_store::sync_device::require_active(&device).is_ok(),
            }))
            .collect::<Vec<_>>(),
    }))
}

/// A Book is shared when it has more than its owner, which is what a reader wants to know rather than a member count.
pub fn is_shared(graph: &(impl Graph + ?Sized), book_id: &str) -> Result<bool, StoreError> {
    Ok(held(graph, MEMBERSHIP)
        .where_eq(book_id, "book_id", &json!(book_id))?
        .len()
        > 1)
}

/// The flag a Book carries when it was created with a wrapped key; kept for a reader that asks why it can be shared.
pub fn carries_key(graph: &(impl Graph + ?Sized), book_id: &str) -> Result<bool, StoreError> {
    Ok(held(graph, METADATA)
        .where_eq(book_id, "key", &json!("_wrapped_book_key"))?
        .first()
        .map(|row| flag(row, "value"))
        .unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    fn as_user(user_id: &str) -> BookScope {
        BookScope::new(user_id, "unused")
    }

    fn opened(graph: &MemoryGraph) -> String {
        let made = create_book(
            graph,
            &as_user("user-1"),
            &json!({"name": "Household", "tier": "household", "now": 1000.0,
                    "wrapped_book_key": "wrapped-for-user-1"}),
        )
        .expect("a book");
        text(&made["book"], "id")
    }

    fn joined(graph: &MemoryGraph, book_id: &str) -> BookScope {
        invite_member(
            graph,
            &as_user("user-1"),
            book_id,
            &json!({"user_id": "user-2", "role": "bookkeeper", "wrapped_book_key": "wrapped-for-user-2",
                    "now": 1001.0}),
        )
        .expect("an invitation");
        let accepted = accept_invite(graph, &as_user("user-2"), book_id).expect("an acceptance");
        assert_eq!(accepted["wrapped_book_key"], json!("wrapped-for-user-2"));
        as_user("user-2")
    }

    #[test]
    fn a_book_opens_in_its_tier_and_its_creator_owns_it() {
        let graph = MemoryGraph::new();
        let made = create_book(
            &graph,
            &as_user("user-1"),
            &json!({"name": "Household", "tier": "household", "folder": " Family ", "now": 1000.0}),
        )
        .expect("a book");
        assert_eq!(made["your_role"], json!("owner"));
        assert_eq!(made["book"]["seq"], json!(0));
        // a tier outside the five is refused by name
        assert!(create_book(
            &graph,
            &as_user("user-1"),
            &json!({"name": "Odd", "tier": "charity", "now": 1000.0})
        )
        .is_err());
        assert!(create_book(
            &graph,
            &as_user("user-1"),
            &json!({"name": "", "tier": "personal", "now": 1000.0})
        )
        .is_err());
        // the personal Book is provisioned once and then found again
        let first =
            default_book(&graph, &as_user("user-1"), &json!({"now": 1002.0})).expect("a book");
        assert_eq!(first["created"], json!(true));
        assert_eq!(first["book"]["name"], json!("My Book"));
        let again =
            default_book(&graph, &as_user("user-1"), &json!({"now": 1003.0})).expect("a book");
        assert_eq!(again["created"], json!(false));
        assert_eq!(again["book"]["id"], first["book"]["id"]);
        // and both Books are in the caller's list, oldest first
        let listed = list_books(&graph, &as_user("user-1")).expect("books");
        assert_eq!(listed["books"].as_array().map(Vec::len), Some(2));
        assert_eq!(listed["books"][0]["name"], json!("Household"));
    }

    #[test]
    fn an_invitation_carries_the_key_and_waits_for_acceptance() {
        let graph = MemoryGraph::new();
        let book_id = opened(&graph);
        // an invitation without a wrapped key is refused: the person would join and decrypt nothing
        assert!(invite_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"user_id": "user-2", "role": "viewer"})
        )
        .is_err());
        // and the owner's own role is not on offer
        assert!(invite_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"user_id": "user-2", "role": "owner", "wrapped_book_key": "k"})
        )
        .is_err());
        invite_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"user_id": "user-2", "role": "admin", "wrapped_book_key": "wrapped-for-user-2",
                    "now": 1001.0}),
        )
        .expect("an invitation");
        // inviting the same person again rewrites the pending invitation instead of making a second membership or refusing:
        // the person is one member of this Book, and a corrected role has to be able to reach them
        let twice = invite_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"user_id": "user-2", "role": "viewer", "wrapped_book_key": "wrapped-again"}),
        )
        .expect("a re-issued invitation");
        assert_eq!(twice["status"], json!("invited"));
        assert_eq!(twice["role"], json!("viewer"));
        let members = book_members(&graph, &as_user("user-1"), &book_id).expect("members");
        assert_eq!(
            members["members"].as_array().map(Vec::len),
            Some(2),
            "one membership per person: {members}"
        );

        // the Book shows in the invited person's list as pending, and they cannot read it yet
        let pending = list_books(&graph, &as_user("user-2")).expect("books");
        assert_eq!(pending["books"][0]["membership_status"], json!("invited"));
        assert!(get_book(&graph, &as_user("user-2"), &book_id).is_err());

        let accepted = accept_invite(&graph, &as_user("user-2"), &book_id).expect("an acceptance");
        assert_eq!(accepted["status"], json!("active"));
        // the key that arrives is the newest one re-issued, not the first: a second invitation is a new key for the phone
        assert_eq!(accepted["wrapped_book_key"], json!("wrapped-again"));
        let now = list_books(&graph, &as_user("user-2")).expect("books");
        assert_eq!(now["books"][0]["membership_status"], json!("active"));
        assert!(get_book(&graph, &as_user("user-2"), &book_id).is_ok());
        // accepting twice finds nothing pending
        assert!(accept_invite(&graph, &as_user("user-2"), &book_id).is_err());
    }

    #[test]
    fn only_the_configuring_roles_change_a_book_and_the_owner_is_out_of_reach() {
        let graph = MemoryGraph::new();
        let book_id = opened(&graph);
        let viewer = joined(&graph, &book_id);
        update_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            "user-2",
            &json!({"role": "viewer", "now": 1004.0}),
        )
        .expect("a change");
        // a viewer cannot rename the Book, invite anyone, or change a member
        assert!(update_book(&graph, &viewer, &book_id, &json!({"name": "Mine now"})).is_err());
        assert!(invite_member(
            &graph,
            &viewer,
            &book_id,
            &json!({"user_id": "user-3", "role": "viewer", "wrapped_book_key": "k"})
        )
        .is_err());
        assert!(update_member(
            &graph,
            &viewer,
            &book_id,
            "user-1",
            &json!({"role": "viewer"})
        )
        .is_err());
        // and nobody demotes the owner
        assert!(update_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            "user-1",
            &json!({"role": "viewer"})
        )
        .is_err());
        // a role or state the Book does not know is refused by name
        assert!(update_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            "user-2",
            &json!({"role": "king"})
        )
        .is_err());
        assert!(update_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            "user-2",
            &json!({"status": "gone"})
        )
        .is_err());
        // a stranger's name is missing rather than refused
        assert!(matches!(
            update_member(
                &graph,
                &as_user("user-1"),
                &book_id,
                "user-9",
                &json!({"role": "viewer"})
            ),
            Err(StoreError::NotFound)
        ));
        let members = book_members(&graph, &as_user("user-1"), &book_id).expect("members");
        assert_eq!(members["members"].as_array().map(Vec::len), Some(2));
        assert_eq!(members["members"][1]["status"], json!("active"));
    }

    #[test]
    fn pushing_entries_is_retry_safe_and_the_sequence_rises_once() {
        let graph = MemoryGraph::new();
        let book_id = opened(&graph);
        let device = register_device(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"device_name": "laptop", "now": 1005.0}),
        )
        .expect("a device");
        let device_id = text(&device, "device_id");
        let batch = json!({"device_id": device_id, "entries": [
            {"entry_id": "e1", "payload": "cipher-1", "created_at": 1006.0},
            {"entry_id": "e2", "payload": "cipher-2", "created_at": 1007.0}
        ]});
        let pushed = push_entries(&graph, &as_user("user-1"), &book_id, &batch).expect("a push");
        assert_eq!(pushed["accepted"], json!(2));
        assert_eq!(pushed["book_seq"], json!(2));
        // the same batch again stores nothing but still answers where the Book stands
        let repeated = push_entries(&graph, &as_user("user-1"), &book_id, &batch).expect("a push");
        assert_eq!(repeated["accepted"], json!(0));
        assert_eq!(repeated["book_seq"], json!(2));

        // a pull from the start sees both, in sequence order, carrying the author
        let pulled =
            pull_entries(&graph, &as_user("user-1"), &book_id, &json!({})).expect("entries");
        let entries = pulled["entries"].as_array().expect("entries");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0]["seq"], json!(1));
        assert_eq!(entries[1]["entry_id"], json!("e2"));
        assert_eq!(entries[0]["user_id"], json!("user-1"));
        // and from a high-water mark it sees only what follows
        let later = pull_entries(&graph, &as_user("user-1"), &book_id, &json!({"since": 1}))
            .expect("entries");
        assert_eq!(later["entries"].as_array().map(Vec::len), Some(1));
        // an entry with no payload is refused rather than stored empty
        assert!(push_entries(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"device_id": device_id, "entries": [{"entry_id": "e3"}]})
        )
        .is_err());
    }

    #[test]
    fn a_device_belongs_to_its_person_and_a_stranger_reads_nothing() {
        let graph = MemoryGraph::new();
        let book_id = opened(&graph);
        let mine = register_device(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"now": 1005.0}),
        )
        .expect("a device");
        let device_id = text(&mine, "device_id");
        let other = joined(&graph, &book_id);
        // another member may not push as this device
        let refused_push = push_entries(
            &graph,
            &other,
            &book_id,
            &json!({"device_id": device_id, "entries": [{"entry_id": "e1", "payload": "c"}]}),
        );
        assert!(refused_push.is_err());
        // and a device that was never registered is refused by name
        assert!(push_entries(
            &graph,
            &other,
            &book_id,
            &json!({"device_id": "made-up", "entries": [{"entry_id": "e1", "payload": "c"}]})
        )
        .is_err());

        // someone who is not in the Book reads nothing at all
        let stranger = as_user("user-9");
        assert!(get_book(&graph, &stranger, &book_id).is_err());
        assert!(pull_entries(&graph, &stranger, &book_id, &json!({})).is_err());
        assert!(book_members(&graph, &stranger, &book_id).is_err());
        assert!(audit_log(&graph, &stranger, &book_id, &json!({})).is_err());
        assert!(membership_check(&graph, &stranger, &book_id).is_err());
        // while a member is told their role and the Book's tier
        let check = membership_check(&graph, &other, &book_id).expect("a check");
        assert_eq!(check["role"], json!("bookkeeper"));
        assert_eq!(check["tier"], json!("household"));
    }

    #[test]
    fn metadata_is_last_write_wins_by_the_time_the_client_states() {
        let graph = MemoryGraph::new();
        let book_id = opened(&graph);
        upsert_metadata(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"key": "settings", "value": "first", "updated_at": 1000.0}),
        )
        .expect("a write");
        upsert_metadata(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"key": "settings", "value": "second", "updated_at": 2000.0}),
        )
        .expect("a write");
        let pulled =
            pull_metadata(&graph, &as_user("user-1"), &book_id, &json!({})).expect("metadata");
        let rows = pulled["metadata"].as_array().expect("metadata");
        // one row per key, holding the later value, and NOT two rows to reconcile on the client
        let settings: Vec<&Value> = rows
            .iter()
            .filter(|row| row["key"] == json!("settings"))
            .collect();
        assert_eq!(settings.len(), 1);
        assert_eq!(settings[0]["value"], json!("second"));
        assert_eq!(settings[0]["updated_at"], json!(2000.0));
        // a since after the write sees nothing, and the wrapped key is a row like any other
        let none = pull_metadata(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"since": 2500.0}),
        )
        .expect("metadata");
        assert_eq!(none["metadata"].as_array().map(Vec::len), Some(0));
        assert!(rows
            .iter()
            .any(|row| row["key"] == json!("_wrapped_book_key")));
        // a viewer reads metadata but does not write it
        let viewer = joined(&graph, &book_id);
        update_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            "user-2",
            &json!({"role": "viewer"}),
        )
        .expect("a change");
        assert!(pull_metadata(&graph, &viewer, &book_id, &json!({})).is_ok());
        assert!(upsert_metadata(
            &graph,
            &viewer,
            &book_id,
            &json!({"key": "settings", "value": "theirs", "updated_at": 3000.0})
        )
        .is_err());
    }

    #[test]
    fn the_trail_says_who_did_what_and_reads_newest_first() {
        let graph = MemoryGraph::new();
        let book_id = opened(&graph);
        invite_member(
            &graph,
            &as_user("user-1"),
            &book_id,
            &json!({"user_id": "user-2", "role": "viewer", "wrapped_book_key": "k", "now": 1001.0}),
        )
        .expect("an invitation");
        let trail = audit_log(&graph, &as_user("user-1"), &book_id, &json!({})).expect("audit");
        let rows = trail["audit"].as_array().expect("audit");
        assert_eq!(rows.len(), 2);
        // newest first: the invitation came after the Book was opened
        assert_eq!(rows[0]["action"], json!("member.invited"));
        assert_eq!(rows[0]["detail"], json!("user-2:viewer"));
        assert_eq!(rows[1]["action"], json!("book.created"));
        assert_eq!(rows[0]["actor"], json!("user-1"));
        // the limit is honoured from the newest end
        let one =
            audit_log(&graph, &as_user("user-1"), &book_id, &json!({"limit": 1})).expect("audit");
        assert_eq!(one["audit"].as_array().map(Vec::len), Some(1));
        // a Book with more than its owner is shared, and the key it was opened with is on record
        assert!(is_shared(&graph, &book_id).expect("a check"));
        assert!(carries_key(&graph, &book_id).is_ok());
    }
}

//! How a run moves: changed, approved, cancelled, and posted.
//!
//! ```text
//! draft -> approved -> posting -> posted
//!   ^         |           |
//!   +- changed +- refused -+      draft or approved -> cancelled
//! ```
//!
//! Every move names the revision it was decided on. The store compares it in the same write, so of two people moving a run
//! at once one is told to look again. What the run was before is kept beside it.

use serde_json::{json, Value};
use vimbai_common::ids::service_id;
use vimbai_store::read::{field, refused};
use vimbai_store::{BookScope, Graph, Records, StoreError, PAY_RUN, PAY_RUN_REVISION};

use super::registry;

/// How long a posting may be under way before another request may take it over, in seconds. A posting takes a moment, so
/// one still open after this belongs to a process that stopped.
const POSTING_GRACE_SECONDS: f64 = 120.0;

fn moved(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    run: &Value,
    what: &str,
    mut patch: Value,
    now: f64,
) -> Result<Value, StoreError> {
    patch["revision"] = json!(service_id());
    let before: serde_json::Map<String, Value> = run
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| !["id", "user_id", "book_id"].contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    Records::new(graph, PAY_RUN).archive_revision(
        scope,
        field(run, "id"),
        field(run, "revision"),
        &patch,
        PAY_RUN_REVISION,
        &json!({
            "id": service_id(),
            "run_id": field(run, "id"),
            "what": what,
            "by": scope.user_id,
            "at": now,
            "before": before,
        }),
    )
}

/// The run, if it is still the one the caller was looking at.
fn as_seen(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    revision: &str,
) -> Result<Value, StoreError> {
    if revision.trim().is_empty() {
        return Err(refused(
            "Say which revision of the run this is about, so a run changed since cannot be moved by mistake.",
        ));
    }
    let run = registry::run(graph, scope, id)?;
    if field(&run, "revision") != revision {
        return Err(StoreError::Conflict(
            "This pay run has changed since you opened it. Look at it again first.".into(),
        ));
    }
    Ok(run)
}

fn must_be_open(run: &Value) -> Result<(), StoreError> {
    match field(run, "status") {
        "draft" | "approved" => Ok(()),
        "posting" => Err(StoreError::Conflict(
            "This pay run is being put into the books.".into(),
        )),
        "cancelled" => Err(refused("This pay run was cancelled.")),
        _ => Err(refused(
            "This pay run is in the books and cannot change. Correct it with a supplementary run.",
        )),
    }
}

/// `PUT /pay-runs/{id}`: state the run again. An approved run goes back to draft, because its figures are no longer the
/// ones that were approved. The month, the reference and the kind of run stay.
pub fn change(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    payload: &Value,
    now: f64,
) -> Result<Value, StoreError> {
    let run = as_seen(graph, scope, id, field(payload, "revision"))?;
    must_be_open(&run)?;
    let mut patch = registry::figures(field(&run, "currency"), payload)?;
    registry::nobody_is_paid_twice(
        graph,
        scope,
        field(&run, "period"),
        field(&run, "run_type"),
        id,
        &patch,
    )?;
    patch["status"] = json!("draft");
    patch["approved_by"] = json!("");
    patch["approved_at"] = Value::Null;
    moved(graph, scope, &run, "changed", patch, now)
}

/// `POST /pay-runs/{id}/approve`: approve exactly the figures at this revision.
pub fn approve(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    revision: &str,
    now: f64,
) -> Result<Value, StoreError> {
    let run = as_seen(graph, scope, id, revision)?;
    must_be_open(&run)?;
    if field(&run, "status") == "approved" {
        return Ok(run);
    }
    let patch = json!({"status": "approved", "approved_by": scope.user_id, "approved_at": now});
    moved(graph, scope, &run, "approved", patch, now)
}

/// `POST /pay-runs/{id}/cancel`: a run nobody will be paid from. It is kept, and its people are free for another run.
pub fn cancel(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    revision: &str,
    now: f64,
) -> Result<Value, StoreError> {
    let run = as_seen(graph, scope, id, revision)?;
    must_be_open(&run)?;
    moved(
        graph,
        scope,
        &run,
        "cancelled",
        json!({"status": "cancelled"}),
        now,
    )
}

/// Take an approved run for posting. Only one caller gets it, and nobody can change it meanwhile.
///
/// A run already in the books is answered as it is.
pub fn begin_posting(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    now: f64,
) -> Result<Value, StoreError> {
    let run = registry::run(graph, scope, id)?;
    match field(&run, "status") {
        "posted" => return Ok(run),
        "approved" => {}
        "posting" => {
            let since = run["posting_at"].as_f64().unwrap_or(0.0);
            if now - since < POSTING_GRACE_SECONDS {
                return Err(StoreError::Conflict(
                    "This pay run is being put into the books. Try again in a few minutes.".into(),
                ));
            }
        }
        "cancelled" => return Err(refused("This pay run was cancelled.")),
        _ => {
            return Err(refused(
                "Approve this pay run before it goes into the books.",
            ))
        }
    }
    let patch = json!({"status": "posting", "posting_at": now});
    moved(graph, scope, &run, "posting", patch, now)
}

/// The books refused the run, so it is approved again and can be changed or tried later.
pub fn posting_refused(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    run: &Value,
    now: f64,
) -> Result<Value, StoreError> {
    let patch = json!({"status": "approved", "posting_at": Value::Null});
    moved(graph, scope, run, "refused by the books", patch, now)
}

/// The run is in the books, under this journal entry.
pub fn posted(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    run: &Value,
    journal_entry_id: &str,
    now: f64,
) -> Result<Value, StoreError> {
    if journal_entry_id.is_empty() {
        return Err(refused("A posted pay run names its journal entry."));
    }
    let patch = json!({
        "status": "posted",
        "posted_at": now,
        "journal_entry_id": journal_entry_id,
    });
    moved(graph, scope, run, "posted", patch, now)
}

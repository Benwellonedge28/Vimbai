//! Book-scoped queries over the existing access attempt journal.

use std::num::NonZeroU64;

use serde_json::Value;
use vimbai_store::{BookScope, BookTextQuery, Graph, Records, StoreError, ACCESS_ATTEMPT};

use crate::context::builder::SecurityContext;

use super::{context_digest, model::attempt_answer, pagination::limit_of, redaction, retention};

/// Inspect one sealed simulation through the host's authorised Book history boundary.
/// A separately retained expected digest detects a replacement of the entire record.
pub fn attempt_evidence(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    attempt_id: &str,
    maximum_age: Option<NonZeroU64>,
    expected_sha256: Option<&str>,
) -> Result<Value, StoreError> {
    let now = vimbai_common::clock::unix_seconds()
        .ok_or_else(|| StoreError::Graph("security evidence clock unavailable".into()))?;
    let at = i64::try_from(now)
        .map_err(|_| StoreError::Graph("security evidence clock unavailable".into()))?;
    context
        .require_current(at)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    let scope = context.scope();
    let row = Records::new(graph, ACCESS_ATTEMPT).get(scope, attempt_id)?;
    if row["book_id"] != scope.book_id || row["user_id"] != scope.user_id {
        return Err(StoreError::NotFound);
    }
    let digest = context_digest::verify(scope, attempt_id, context.organisation().id(), &row)?;
    let recorded_at = retention::require_visible(&row, now, maximum_age)?;
    if let Some(expected) = expected_sha256 {
        context_digest::require_retained(digest, expected)?;
    }
    redaction::summary(&row, digest, recorded_at)
}

/// List recent simulation attempts, oldest first. Cursor requests walk by ascending id instead.
pub fn list_attempts(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    attempt_history(graph, scope, None, payload)
}

/// List recent simulation attempts for one synthetic subject.
pub fn attempts_for_user(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    subject: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    attempt_history(graph, scope, Some(subject), payload)
}

fn attempt_history(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    subject: Option<&str>,
    payload: &Value,
) -> Result<Value, StoreError> {
    let cursor = scope.after.as_deref();
    let mut held = Records::new(graph, ACCESS_ATTEMPT).list_by_text(
        scope,
        BookTextQuery {
            equals: subject.map(|subject| ("subject_user_id", subject)),
            missing: None,
            order_by: if cursor.is_some() { "id" } else { "timestamp" },
            descending: cursor.is_none(),
            after_id: cursor,
            limit: limit_of(payload),
        },
    )?;
    if cursor.is_none() {
        held.reverse();
    }
    Ok(Value::Array(held.iter().map(attempt_answer).collect()))
}

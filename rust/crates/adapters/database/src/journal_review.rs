//! Transactional verification of the durable votes underlying a hosted approval.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::{
    journal_admission::{capture_review_vote, verify_review_vote},
    journal_security::{protected_review_vote_id, JournalSecurityGuard},
    read::field,
    BookScope, RecordKind, StoreError, PROTECTED_WORKFLOW_INSTANCE, PROTECTED_WORKFLOW_VOTE,
};

pub(crate) const VOTE_ADMISSION_FIELD: &str = "reviewer_admission_v1";

pub(crate) fn attach_vote_admission(
    kind: RecordKind,
    record: &mut Value,
    guard: &JournalSecurityGuard,
) -> Result<(), StoreError> {
    if record.get(VOTE_ADMISSION_FIELD).is_some() {
        return Err(invalid_vote());
    }
    if kind == PROTECTED_WORKFLOW_VOTE {
        if let Some(admission) = guard.admission() {
            record[VOTE_ADMISSION_FIELD] = capture_review_vote(admission)?;
        }
    }
    Ok(())
}

pub(crate) fn lock_hosted_review(
    scope: &BookScope,
    guard: &JournalSecurityGuard,
    mut read: impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
) -> Result<Option<i64>, StoreError> {
    let Some(approval) = guard.hosted_approval() else {
        return Ok(None);
    };
    let book = &scope.book_id;
    let review = read(
        PROTECTED_WORKFLOW_INSTANCE.label,
        Some(book),
        &approval.review_id,
    )?
    .ok_or_else(invalid_vote)?;
    if review.get("restored").is_some()
        || field(&review, "id") != approval.review_id
        || field(&review, "book_id") != approval.book_id
        || field(&review, "user_id") != approval.maker_id
        || field(&review, "authority_revision") != approval.authority_revision
        || field(&review, "command_sha256") != approval.command_sha256
        || field(&review, "operation_key_sha256") != approval.operation_key_sha256
        || review["expires_at"].as_u64() != Some(approval.expires_at)
    {
        return Err(invalid_vote());
    }

    let tasks = review["tasks"]
        .as_array()
        .filter(|tasks| !tasks.is_empty() && tasks.len() == approval.reviewers.len())
        .ok_or_else(invalid_vote)?;
    let mut assignments = BTreeMap::new();
    for task in tasks {
        let reviewer = field(task, "assigned_to_user_id");
        let task_id = field(task, "task_id");
        if reviewer.is_empty()
            || reviewer == approval.maker_id
            || task_id.is_empty()
            || assignments.insert(reviewer, task_id).is_some()
        {
            return Err(invalid_vote());
        }
    }
    let expected: BTreeSet<_> = approval.reviewers.iter().map(String::as_str).collect();
    if !assignments.keys().copied().eq(expected) {
        return Err(invalid_vote());
    }

    let mut latest = 0;
    let mut deadline = i64::MAX;
    for (reviewer, task_id) in assignments {
        let vote_id = protected_review_vote_id(&approval.review_id, task_id);
        let record =
            read(PROTECTED_WORKFLOW_VOTE.label, Some(book), &vote_id)?.ok_or_else(invalid_vote)?;
        let time = record["approved_at"].as_u64().ok_or_else(invalid_vote)?;
        if record.get("restored").is_some()
            || field(&record, "review_id") != approval.review_id
            || field(&record, "task_id") != task_id
            || field(&record, "user_id") != reviewer
            || field(&record, "status") != "approve"
            || time > approval.approved_at
        {
            return Err(invalid_vote());
        }
        latest = latest.max(time);
        deadline = deadline.min(verify_review_vote(
            &record[VOTE_ADMISSION_FIELD],
            reviewer,
            book,
            &mut read,
        )?);
    }
    if latest != approval.approved_at {
        return Err(invalid_vote());
    }
    require_current_deadline(guard, Some(deadline))?;
    Ok(Some(deadline))
}

pub(crate) fn require_current_deadline(
    guard: &JournalSecurityGuard,
    reviewer_deadline: Option<i64>,
) -> Result<(), StoreError> {
    let now = guard.checked_now()?;
    if reviewer_deadline.is_some_and(|deadline| now >= deadline) {
        return Err(invalid_vote());
    }
    Ok(())
}

pub(crate) fn invalid_vote() -> StoreError {
    StoreError::Forbidden("journal review requires current authenticated votes".into())
}

//! Append-only journal reviews built from workflow task records.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use vimbai_common::{clock::unix_seconds, hash::sha256_hex};
use vimbai_store::{
    journal_security::{protected_review_vote_id, JournalSecurityGuard},
    read::{field, refused},
    BookScope, Graph, Records, StoreError, PROTECTED_WORKFLOW_INSTANCE, PROTECTED_WORKFLOW_VOTE,
};

pub struct ReviewBinding {
    pub authority_revision: String,
    pub command_sha256: String,
    pub operation_key_sha256: String,
    pub expires_at: u64,
}

impl ReviewBinding {
    fn require_guard(
        &self,
        scope: &BookScope,
        guard: &JournalSecurityGuard,
    ) -> Result<(), StoreError> {
        guard.require_workflow_binding(
            scope,
            &self.authority_revision,
            &self.command_sha256,
            &self.operation_key_sha256,
        )
    }
}

pub struct JournalReview {
    pub id: String,
    pub maker_id: String,
    pub binding: ReviewBinding,
    book_id: String,
    tasks: Vec<Value>,
}

impl JournalReview {
    pub fn reviewers(&self) -> impl Iterator<Item = &str> {
        self.tasks
            .iter()
            .map(|task| field(task, "assigned_to_user_id"))
    }

    fn require_guard(
        &self,
        scope: &BookScope,
        guard: &JournalSecurityGuard,
    ) -> Result<(), StoreError> {
        if self.book_id != scope.book_id {
            return Err(StoreError::NotFound);
        }
        self.binding.require_guard(scope, guard)
    }

    fn require_current(&self, now: u64) -> Result<(), StoreError> {
        if now >= self.binding.expires_at {
            return Err(StoreError::Conflict("journal review expired".into()));
        }
        Ok(())
    }
}

pub fn start(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    binding: &ReviewBinding,
    reviewers: &[String],
    security: &JournalSecurityGuard,
) -> Result<JournalReview, StoreError> {
    binding.require_guard(scope, security)?;
    let now = clock()?;
    if binding.expires_at <= now || reviewers.is_empty() {
        return Err(refused(
            "journal review requires current terms and assigned reviewers",
        ));
    }
    let mut unique = BTreeSet::new();
    let mut tasks = Vec::with_capacity(reviewers.len());
    for reviewer in reviewers {
        if reviewer.is_empty()
            || reviewer.trim() != reviewer
            || reviewer.chars().any(char::is_control)
            || reviewer == &scope.user_id
            || !unique.insert(reviewer)
        {
            return Err(refused(
                "journal review requires distinct reviewers other than the maker",
            ));
        }
        tasks.push(super::workflow::task_from(
            &json!({"step_id": "journal-review", "assignee_user_id": reviewer}),
            &now.to_string(),
        ));
    }
    let id = sha256_hex(
        json!([
            "vimbai.workflow-journal-request.v1",
            scope.book_id,
            scope.user_id,
            binding.operation_key_sha256,
        ])
        .to_string()
        .as_bytes(),
    );
    let records = Records::new(graph, PROTECTED_WORKFLOW_INSTANCE);
    let record = match records.create_protected_workflow(
        scope,
        &json!({
            "id": id,
            "authority_revision": binding.authority_revision,
            "command_sha256": binding.command_sha256,
            "operation_key_sha256": binding.operation_key_sha256,
            "expires_at": binding.expires_at,
            "tasks": tasks,
        }),
        security,
    ) {
        Ok(record) => record,
        Err(StoreError::Conflict(_)) => records.get_protected_workflow(scope, &id, security)?,
        Err(error) => return Err(error),
    };
    let review = read_record(&record)?;
    if review.maker_id != scope.user_id
        || review.binding.authority_revision != binding.authority_revision
        || review.binding.command_sha256 != binding.command_sha256
        || review.binding.operation_key_sha256 != binding.operation_key_sha256
        || !review.reviewers().eq(reviewers.iter().map(String::as_str))
    {
        return Err(StoreError::Conflict(
            "operation key already belongs to a different journal review".into(),
        ));
    }
    review.require_current(clock()?)?;
    Ok(review)
}

pub fn get(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
    security: &JournalSecurityGuard,
) -> Result<JournalReview, StoreError> {
    let record = Records::new(graph, PROTECTED_WORKFLOW_INSTANCE)
        .get_protected_workflow(scope, id, security)?;
    let review = read_record(&record)?;
    if review.maker_id != scope.user_id
        && !review.reviewers().any(|reviewer| reviewer == scope.user_id)
    {
        return Err(StoreError::NotFound);
    }
    review.require_current(clock()?)?;
    Ok(review)
}

pub fn approve(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    review: &JournalReview,
    security: &JournalSecurityGuard,
) -> Result<(), StoreError> {
    review.require_guard(scope, security)?;
    let now = clock()?;
    review.require_current(now)?;
    let task = review
        .tasks
        .iter()
        .find(|task| field(task, "assigned_to_user_id") == scope.user_id)
        .ok_or_else(|| {
            StoreError::Forbidden("journal review task is not assigned to this actor".into())
        })?;
    if scope.user_id == review.maker_id {
        return Err(StoreError::Forbidden(
            "journal maker cannot approve their own task".into(),
        ));
    }
    let task_id = field(task, "task_id");
    let id = protected_review_vote_id(&review.id, task_id);
    let records = Records::new(graph, PROTECTED_WORKFLOW_VOTE);
    match records.create_protected_workflow(
        scope,
        &json!({
            "id": id,
            "review_id": review.id,
            "task_id": task_id,
            "status": "approve",
            "approved_at": now,
        }),
        security,
    ) {
        Ok(_) => Ok(()),
        Err(StoreError::Conflict(_)) => {
            let vote = records.get_protected_workflow(scope, &id, security)?;
            verify_vote(review, task, &vote, now).map(|_| ())
        }
        Err(error) => Err(error),
    }
}

/// Only the maker may collect all durable approved tasks.
pub fn approved_at(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    review: &JournalReview,
    security: &JournalSecurityGuard,
) -> Result<u64, StoreError> {
    review.require_guard(scope, security)?;
    let now = clock()?;
    review.require_current(now)?;
    if scope.user_id != review.maker_id {
        return Err(StoreError::NotFound);
    }
    let records = Records::new(graph, PROTECTED_WORKFLOW_VOTE);
    let mut latest = 0;
    for task in &review.tasks {
        let task_id = field(task, "task_id");
        let vote = records
            .get_protected_workflow(
                scope,
                &protected_review_vote_id(&review.id, task_id),
                security,
            )
            .map_err(|error| match error {
                StoreError::NotFound => {
                    StoreError::Conflict("journal review is awaiting approval".into())
                }
                error => error,
            })?;
        latest = latest.max(verify_vote(review, task, &vote, now)?);
    }
    Ok(latest)
}

fn verify_vote(
    review: &JournalReview,
    task: &Value,
    vote: &Value,
    now: u64,
) -> Result<u64, StoreError> {
    let time = vote["approved_at"].as_u64().ok_or_else(invalid)?;
    if vote.get("restored").is_some()
        || field(vote, "review_id") != review.id
        || field(vote, "task_id") != field(task, "task_id")
        || field(vote, "user_id") != field(task, "assigned_to_user_id")
        || field(vote, "status") != "approve"
        || time > now
        || time >= review.binding.expires_at
    {
        return Err(invalid());
    }
    Ok(time)
}

fn read_record(record: &Value) -> Result<JournalReview, StoreError> {
    if record.get("restored").is_some() {
        return Err(invalid());
    }
    let tasks = record["tasks"]
        .as_array()
        .filter(|tasks| !tasks.is_empty())
        .ok_or_else(invalid)?;
    let mut seen_tasks = BTreeSet::new();
    let mut seen_reviewers = BTreeSet::new();
    let maker = field(record, "user_id");
    for task in tasks {
        let id = field(task, "task_id");
        let reviewer = field(task, "assigned_to_user_id");
        if id.is_empty()
            || reviewer.is_empty()
            || reviewer == maker
            || !seen_tasks.insert(id)
            || !seen_reviewers.insert(reviewer)
        {
            return Err(invalid());
        }
    }
    if maker.is_empty() || field(record, "id").is_empty() {
        return Err(invalid());
    }
    Ok(JournalReview {
        id: field(record, "id").to_owned(),
        maker_id: maker.to_owned(),
        book_id: field(record, "book_id").to_owned(),
        tasks: tasks.clone(),
        binding: ReviewBinding {
            authority_revision: field(record, "authority_revision").to_owned(),
            command_sha256: field(record, "command_sha256").to_owned(),
            operation_key_sha256: field(record, "operation_key_sha256").to_owned(),
            expires_at: record["expires_at"].as_u64().ok_or_else(invalid)?,
        },
    })
}

fn clock() -> Result<u64, StoreError> {
    unix_seconds().ok_or_else(|| StoreError::Graph("trusted workflow clock is unavailable".into()))
}

fn invalid() -> StoreError {
    StoreError::Conflict("stored protected journal review is invalid".into())
}

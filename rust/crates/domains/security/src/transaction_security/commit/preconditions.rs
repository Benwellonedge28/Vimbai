//! Recheck reviewer permission and cap the write deadline at approval expiry.

use std::collections::BTreeSet;

use vimbai_store::{read::refused, StoreError};

use crate::{context::builder::SecurityContext, policies::registry::StoredAuthority};

pub(super) fn reviewer_deadline(
    authority: &StoredAuthority,
    context: &SecurityContext,
    reviewers: &[String],
    required: usize,
    approved_at: i64,
    now: i64,
    mut deadline: i64,
) -> Result<i64, StoreError> {
    let mut reviewed = BTreeSet::new();
    for reviewer in reviewers {
        if reviewer.is_empty()
            || reviewer.trim() != reviewer
            || reviewer.chars().any(char::is_control)
            || reviewer == context.actor().id()
            || !reviewed.insert(reviewer.as_str())
        {
            return Err(refused(
                "journal approval requires distinct reviewers other than the maker",
            ));
        }
        if !authority.reviewer_may_approve(reviewer, approved_at)
            || !authority.reviewer_may_approve(reviewer, now)
        {
            return Err(StoreError::Forbidden(
                "a journal reviewer lacks current approval permission".into(),
            ));
        }
        for change in authority.assignment_changes(reviewer) {
            if change > now {
                deadline = deadline.min(change);
            }
        }
    }
    if reviewed.len() < required {
        return Err(StoreError::Forbidden(
            "journal approval quorum is incomplete".into(),
        ));
    }
    Ok(deadline)
}

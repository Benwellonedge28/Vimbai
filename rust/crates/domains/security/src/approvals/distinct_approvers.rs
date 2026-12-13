//! Validate and extend a review roster without double counting.

use serde_json::Value;
use std::collections::BTreeSet;
use vimbai_store::{read::field, BookScope, StoreError};

pub(super) fn review_roster(
    scope: &BookScope,
    proposal: &Value,
    required: usize,
) -> Result<(Vec<String>, bool), StoreError> {
    let mut reviewers: Vec<String> = serde_json::from_value(proposal["reviewers"].clone())
        .map_err(|_| StoreError::Graph("stored proposal reviewers are unreadable".into()))?;
    let distinct: BTreeSet<_> = reviewers.iter().collect();
    if distinct.len() != reviewers.len()
        || reviewers.len() > required
        || reviewers
            .iter()
            .any(|reviewer| reviewer.is_empty() || reviewer == field(proposal, "proposed_by"))
    {
        return Err(StoreError::Graph(
            "stored proposal reviewer roster is invalid".into(),
        ));
    }
    if reviewers.contains(&scope.user_id) {
        return Ok((reviewers, false));
    }
    if reviewers.len() == required {
        return Err(StoreError::Conflict(
            "proposal already has its required reviewers".into(),
        ));
    }

    reviewers.push(scope.user_id.clone());
    Ok((reviewers, true))
}

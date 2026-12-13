//! Issue and validate bound, server-generated challenges for delegated journals.

use serde_json::{json, Value};
use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
use vimbai_store::{
    journal_security::JournalSecurityGuard, read::field, Graph, Records, StoreError,
    DELEGATION_JOURNAL_CHALLENGE,
};

use crate::{
    concurrency_security::commit_preconditions,
    context::builder::SecurityContext,
    cryptographic_policy::randomness_requirements::record_salt,
    evaluation::{EvaluationBudget, ProtectedRequest},
    ledger_security::contract::authorise_manual_journal,
    policies::{registry::StoredAuthority, versioning::epoch::validate_revision},
    transaction_security::commit::{decision_freshness, policy_epoch::JournalDelegationPolicy},
};

pub fn issue_journal_challenge(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    request: &ProtectedRequest<'_>,
    evaluation_budget: EvaluationBudget,
    operation_key: &str,
) -> Result<Value, StoreError> {
    let now = clock()?;
    let policy = require_current_policy(context, authority, now)?;
    let guard = authorise_manual_journal(
        context,
        request,
        authority,
        evaluation_budget,
        operation_key,
    )?;
    let issued_at = seconds(now)?;
    let snapshot_limit = seconds(commit_preconditions::journal_deadline(
        context, authority, now,
    )?)?;
    let expires_at = issued_at
        .checked_add(policy.challenge_seconds.get())
        .ok_or_else(unavailable)?
        .min(snapshot_limit);
    let guard = guard.before_unix_seconds(expires_at)?;
    let nonce = sha256_hex(&record_salt()?);
    let command = sha256_hex(request.canonical_command);
    Records::new(graph, DELEGATION_JOURNAL_CHALLENGE).create_protected_workflow(
        context.scope(),
        &json!({
            "id": nonce, "authority_revision": authority.revision_digest(),
            "command_sha256": command,
            "issued_at": issued_at, "expires_at": expires_at,
        }),
        &guard,
    )?;
    Ok(json!({
        "nonce": nonce, "expires_at": expires_at, "authority_revision": authority.revision_digest(),
        "command_sha256": command, "operation": "journal:post",
    }))
}

pub(crate) fn load_expiry(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    nonce: &str,
    canonical: &[u8],
    guard: &JournalSecurityGuard,
    now: i64,
) -> Result<u64, StoreError> {
    validate_revision(nonce)?;
    guard.require_command(context.scope(), canonical)?;
    let scope = context.scope();
    let invalid = || StoreError::Forbidden("delegation challenge is unavailable or expired".into());
    let row = Records::new(graph, DELEGATION_JOURNAL_CHALLENGE)
        .get_protected_workflow(scope, nonce, guard)
        .map_err(|error| match error {
            StoreError::NotFound => invalid(),
            other => other,
        })?;
    let now = seconds(now)?;
    let deadline = row["expires_at"]
        .as_u64()
        .filter(|expires| *expires > now)
        .ok_or_else(invalid)?;
    if row.get("restored").is_some()
        || field(&row, "id") != nonce
        || field(&row, "book_id") != scope.book_id
        || field(&row, "user_id") != scope.user_id
        || field(&row, "authority_revision") != authority.revision_digest()
        || field(&row, "command_sha256") != sha256_hex(canonical)
        || row["issued_at"].as_u64().is_none_or(|issued| issued > now)
    {
        return Err(invalid());
    }
    Ok(deadline)
}

pub(crate) fn require_current_policy<'a>(
    context: &SecurityContext,
    authority: &'a StoredAuthority,
    now: i64,
) -> Result<&'a JournalDelegationPolicy, StoreError> {
    authority.require_scope(context)?;
    decision_freshness::require_fresh_authority(context, authority, now)?;
    let policy = authority.journal_delegation.as_ref().ok_or_else(|| {
        StoreError::Forbidden("Book has no signed journal delegation policy".into())
    })?;
    if context.journal_admission().is_none()
        || !authority.role_permits(&policy.principal, "journal:post", now)
    {
        return Err(StoreError::Forbidden(
            "signed journal delegation is no longer eligible".into(),
        ));
    }
    Ok(policy)
}

pub(crate) fn clock() -> Result<i64, StoreError> {
    unix_microseconds().ok_or_else(unavailable)
}

pub(crate) fn seconds(micros: i64) -> Result<u64, StoreError> {
    u64::try_from(micros.div_euclid(1_000_000)).map_err(|_| unavailable())
}

fn unavailable() -> StoreError {
    StoreError::Graph("delegation challenge time is unavailable".into())
}

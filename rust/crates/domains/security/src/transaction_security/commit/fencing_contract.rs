//! Compose signed delegation verification with the existing protected journal guard.

use vimbai_common::hash::sha256_hex;
use vimbai_store::{
    delegation_usage::DelegationUse, journal_security::JournalSecurityGuard, Graph, StoreError,
};

use crate::{
    context::builder::SecurityContext,
    delegation::{
        chains::verify_chain,
        grants::SignedGrant,
        verification::{verify_operation, OperationChallenge},
    },
    evaluation::{EvaluationBudget, ProtectedRequest},
    ledger_security::contract::authorise_manual_journal,
    offline_security::time::{
        clock_rollback::ClockAnchor, trusted_time_contract::TrustedTimeWindow,
    },
    policies::registry::StoredAuthority,
    transaction_security::replay::nonce_policy,
};

pub struct JournalDelegationProof<'a> {
    pub nonce: &'a str,
    pub grants: &'a [SignedGrant<'a>],
    pub leaf_spki: &'a [u8],
    pub envelope: &'a str,
}

pub fn prepare_delegated_journal(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    request: &ProtectedRequest<'_>,
    budget: EvaluationBudget,
    operation_key: &str,
    proof: JournalDelegationProof<'_>,
) -> Result<JournalSecurityGuard, StoreError> {
    let guard = authorise_manual_journal(context, request, authority, budget, operation_key)?;
    let now = nonce_policy::clock()?;
    let policy = nonce_policy::require_current_policy(context, authority, now)?;
    let seconds = nonce_policy::seconds(now)?;
    let time = TrustedTimeWindow::from_provider(
        seconds,
        seconds,
        0,
        ClockAnchor::from_retained_bound(seconds),
    )?;
    let expires_at = nonce_policy::load_expiry(
        graph,
        context,
        authority,
        proof.nonce,
        request.canonical_command,
        &guard,
        now,
    )?;
    let verified = verify_chain(
        &policy.root,
        proof.grants,
        &policy.revocations,
        &policy.chain_budget,
        time,
    )?;
    let challenge = OperationChallenge {
        nonce: proof.nonce,
        expires_at,
        device_id: None,
        operation: "journal:post",
        command: request.canonical_command,
    };
    let verified = verify_operation(
        &verified,
        context,
        &challenge,
        proof.envelope,
        proof.leaf_spki,
        policy.proof_bytes,
        time,
        authority.revision_digest(),
        &policy.revocations,
    )?;
    let deadline = authority
        .assignment_changes(&policy.principal)
        .filter(|change| *change > now)
        .map(nonce_policy::seconds)
        .try_fold(verified.deadline(), |end, change| {
            change.map(|change| end.min(change))
        })?;
    let consumption = DelegationUse::from_verified_proof(
        context.scope(),
        authority.revision_digest(),
        &sha256_hex(request.canonical_command),
        verified.nonce(),
        verified.ordinal(),
        verified
            .quotas()
            .iter()
            .map(|quota| (quota.id.clone(), quota.maximum_operations)),
    )?;
    guard
        .before_unix_seconds(deadline)?
        .with_delegation(context.scope(), consumption)
}

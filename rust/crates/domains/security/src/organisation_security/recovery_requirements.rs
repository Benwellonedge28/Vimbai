//! Report a live recovery preflight only for a fully verified Book ledger.

use serde_json::{json, Value};
use vimbai_store::{read::field, StoreError};

use crate::{
    context::builder::SecurityContext,
    policies::registry::StoredAuthority,
    recovery::{identity_requirements, policy_requirements},
    verification::{
        evidence_verification::SignedLedgerCheckpoint, invariants,
        transaction_verification::LedgerPrefix,
    },
};

use super::{membership_evidence, security_domain};

pub fn preflight(
    context: &SecurityContext,
    authority: &StoredAuthority,
    checkpoint: &SignedLedgerCheckpoint,
    report: &Value,
    captured: usize,
    observed_retained_head: &str,
    now: u64,
) -> Result<Value, StoreError> {
    let session_expiry = identity_requirements::require_live_identity(context, now)?;
    let scope = membership_evidence::require_owning_membership(context)?;
    security_domain::require_live_domain(context, checkpoint, now)?;
    let policy_expiry = policy_requirements::require_live_revision(context, authority, now)?;
    if !invariants::verification_complete(report, captured)?
        || report["valid"].as_bool() != Some(true)
    {
        return Err(StoreError::Conflict(
            "live ledger failed recovery preflight verification".into(),
        ));
    }
    let captured = u64::try_from(captured)
        .map_err(|_| StoreError::Conflict("recovery snapshot count overflow".into()))?;
    if checkpoint.prefix().entries() > captured {
        return Err(StoreError::Conflict(
            "live ledger predates its retained checkpoint".into(),
        ));
    }
    let observed = LedgerPrefix::from_verified_walk(
        checkpoint.prefix().entries(),
        observed_retained_head.to_owned(),
    )?;
    checkpoint.prefix().require_match(&observed)?;
    let current =
        LedgerPrefix::from_verified_walk(captured, field(report, "head_hash").to_owned())?;
    Ok(json!({
        "stage": "live_recovery_preflight",
        "book_id": context.scope().book_id,
        "organisation_id": context.organisation().id(),
        "authority_scope": scope,
        "policy_revision": authority.revision_digest(),
        "checkpoint_sequence": checkpoint.sequence(),
        "checkpoint_digest": checkpoint.digest(),
        "current_prefix": current,
        "mfa_verified": context.has_verified_mfa(),
        "verified_at": now,
        "authority_expires_at": session_expiry.min(policy_expiry).min(checkpoint.expires_at()),
    }))
}

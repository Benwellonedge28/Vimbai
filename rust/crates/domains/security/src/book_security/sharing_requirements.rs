//! Bind a sharing decision to one recipient, role and wrapped key.

use std::{collections::BTreeSet, num::NonZeroUsize};

use serde_json::{json, Map, Value};
use vimbai_common::{clock::unix_seconds, hash::sha256_hex};
use vimbai_store::{journal_security::JournalSecurityGuard, read::refused, StoreError};

use crate::{
    context::{action::Action, builder::SecurityContext, resource::Resource},
    evaluation::{EvaluationBudget, ProtectedRequest},
    foundation::{results, validation::identifier},
    organisation_security::{external_access, privileged_access},
    policies::registry::StoredAuthority,
    resource_security::memory_requirements::require_json_bytes,
};

use super::access_requirements;

/// Populate this from identity and tenancy verification, independently of invitation input.
pub struct VerifiedRecipient<'a> {
    pub actor_id: &'a str,
    pub organisation: Option<&'a str>,
}

pub use vimbai_store::protected_book_sharing::canonical_invitation;

/// The hosting executor supplies the verified recipient and must consume the guard
/// with the same command at its durable invitation boundary.
pub fn authorise_invitation(
    context: &SecurityContext,
    authority: &StoredAuthority,
    recipient: VerifiedRecipient<'_>,
    payload: &Value,
    byte_budget: NonZeroUsize,
    evaluation: EvaluationBudget,
    key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    require_json_bytes(payload, byte_budget)?;
    authority.require_scope(context)?;
    let time =
        unix_seconds().ok_or_else(|| StoreError::Graph("sharing clock is unavailable".into()))?;
    privileged_access::require_current_administration(context, time)?;
    let internal = external_access::require_sharing_scope(
        context,
        recipient.organisation,
        authority.external_sharing,
    )?;
    let actor = payload["user_id"]
        .as_str()
        .ok_or_else(|| refused("security.sharing.invalid_recipient"))?;
    if actor != recipient.actor_id || actor == context.actor().id() {
        return Err(StoreError::Forbidden(
            "security.sharing.recipient_mismatch".into(),
        ));
    }
    let role = payload["role"]
        .as_str()
        .ok_or_else(|| refused("security.sharing.invalid_role"))?;
    identifier(role).map_err(results::invalid)?;
    let wrapped = payload["wrapped_book_key"]
        .as_str()
        .filter(|data| !data.is_empty())
        .ok_or_else(|| refused("security.sharing.missing_wrapped_key"))?;
    let command = canonical_invitation(payload);
    let attributes = Map::from_iter([
        ("role".into(), json!(role)),
        ("external".into(), json!(!internal)),
        (
            "wrapped_key_sha256".into(),
            json!(sha256_hex(wrapped.as_bytes())),
        ),
    ]);
    let resource =
        Resource::new(context.scope().book_id.clone(), actor.into()).map_err(results::invalid)?;
    let action = Action::new("invite".into()).map_err(results::invalid)?;
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "book-share",
        &resource,
        &action,
        &command,
        &attributes,
        &decimals,
    )
    .map_err(results::invalid)?;
    access_requirements::authorise_with_key(context, authority, &request, evaluation, key)
}

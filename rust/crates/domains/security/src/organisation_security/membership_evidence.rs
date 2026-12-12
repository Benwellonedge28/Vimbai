//! Distinguish an independent Book member from an organisation-bound member.

use serde::Serialize;
use vimbai_store::StoreError;

use crate::{book_security::ownership_evidence, context::builder::SecurityContext};

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum AuthorityScope {
    IndependentBook,
    OwningOrganisation,
}

pub(super) fn require_owning_membership(
    context: &SecurityContext,
) -> Result<AuthorityScope, StoreError> {
    // The provider validates the membership role when it creates this context.
    ownership_evidence::require_current_book_binding(context)?;
    Ok(match context.organisation().id() {
        Some(_) => AuthorityScope::OwningOrganisation,
        None => AuthorityScope::IndependentBook,
    })
}

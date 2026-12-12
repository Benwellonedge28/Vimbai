//! Evaluate an owning-organisation hold in the signed policy for this Book.

use vimbai_store::StoreError;

use crate::{context::builder::SecurityContext, organisation_security::suspension};

pub(super) fn validate(target: Option<&str>, owner: Option<&str>) -> Result<(), StoreError> {
    suspension::validate(target, owner)
}

pub(super) fn require_admitted(
    target: Option<&str>,
    context: &SecurityContext,
) -> Result<(), StoreError> {
    suspension::require_active(target, context.organisation().id())
}

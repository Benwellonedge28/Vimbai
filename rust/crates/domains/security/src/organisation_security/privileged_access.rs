//! Require live hosted identity and proved ownership for a protected administrative operation.

use vimbai_store::StoreError;

use crate::{context::builder::SecurityContext, recovery::identity_requirements};

pub(crate) fn require_current_administration(
    context: &SecurityContext,
    now: u64,
) -> Result<(), StoreError> {
    // The caller obtains this context through the tenancy administrator admission path.
    identity_requirements::require_live_identity(context, now)?;
    super::membership_evidence::require_owning_membership(context)?;
    Ok(())
}

//! Bind execution and comparison to the exact verified authority envelope.

use vimbai_store::StoreError;

use crate::{context::builder::SecurityContext, policies::registry::StoredAuthority};

pub(crate) struct PolicyEpoch<'a> {
    pub(crate) revision: &'a str,
    pub(crate) envelope: &'a str,
}

impl<'a> PolicyEpoch<'a> {
    pub(crate) fn admit(
        context: &SecurityContext,
        authority: &'a StoredAuthority,
    ) -> Result<Self, StoreError> {
        authority.require_scope(context)?;
        Ok(Self {
            revision: authority.revision_digest(),
            envelope: authority.envelope_digest(),
        })
    }

    pub(crate) fn require_unchanged(&self, observed: &StoredAuthority) -> Result<(), StoreError> {
        if self.revision != observed.revision_digest()
            || self.envelope != observed.envelope_digest()
        {
            return Err(StoreError::Conflict(
                "security.policy.authority_epoch_changed".into(),
            ));
        }
        Ok(())
    }
}

//! Bind revalidation to the connected authority's observed revocation state.

use vimbai_store::{read::refused, StoreError};

use crate::{
    context::builder::SecurityContext, foundation::validation::identifier,
    key_policy::security_domains::KeyDomain, policies::versioning::epoch::validate_revision,
};

use super::super::permissions::lease::VerifiedLease;

pub struct RevocationState {
    domain: KeyDomain,
    device: String,
    epoch: String,
    device_revoked: bool,
}

impl RevocationState {
    /// The host obtains this from its verified authority, independently of the replica.
    pub fn from_authority(
        domain: KeyDomain,
        device: String,
        epoch: String,
        device_revoked: bool,
    ) -> Result<Self, StoreError> {
        validate_revision(&epoch)?;
        identifier(&device).map_err(|_| refused("invalid revocation device identifier"))?;
        Ok(Self {
            domain,
            device,
            epoch,
            device_revoked,
        })
    }

    pub(super) fn require_current(
        &self,
        lease: &VerifiedLease,
        context: &SecurityContext,
    ) -> Result<(), StoreError> {
        self.domain.require_context(context)?;
        if self.device_revoked
            || self.device != lease.device_id()
            || self.epoch != lease.revocation_epoch()
        {
            return Err(StoreError::Forbidden(
                "offline authority revision is no longer eligible for reconciliation".into(),
            ));
        }
        Ok(())
    }
}

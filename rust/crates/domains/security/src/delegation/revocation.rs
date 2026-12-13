//! Reject a chain if its retained authority or any ancestor has been revoked.

use std::collections::BTreeSet;

use vimbai_store::StoreError;

use crate::{
    key_policy::security_domains::KeyDomain, policies::versioning::epoch::validate_revision,
};

pub struct DelegationRevocations {
    domain: KeyDomain,
    epoch: String,
    grants: BTreeSet<String>,
    keys: BTreeSet<String>,
}

impl DelegationRevocations {
    pub fn from_authority(
        domain: KeyDomain,
        epoch: String,
        grants: BTreeSet<String>,
        keys: BTreeSet<String>,
    ) -> Result<Self, StoreError> {
        validate_revision(&epoch)?;
        for digest in grants.iter().chain(&keys) {
            validate_revision(digest)?;
        }
        Ok(Self {
            domain,
            epoch,
            grants,
            keys,
        })
    }

    pub(crate) fn require_current(
        &self,
        domain: &KeyDomain,
        epoch: &str,
        issuer: &str,
        delegate: &str,
        grant: &str,
    ) -> Result<(), StoreError> {
        require_epoch(epoch, &self.epoch)?;
        if domain != &self.domain
            || self.grants.contains(grant)
            || self.keys.contains(issuer)
            || self.keys.contains(delegate)
        {
            return Err(revoked());
        }
        Ok(())
    }
}

pub(crate) fn require_epoch(grant_epoch: &str, retained_epoch: &str) -> Result<(), StoreError> {
    if grant_epoch != retained_epoch {
        return Err(revoked());
    }
    Ok(())
}

fn revoked() -> StoreError {
    StoreError::Forbidden("delegation has lost its current authority".into())
}

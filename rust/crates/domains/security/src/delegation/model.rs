//! Represent independently admitted roots and verified delegation links.

use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::{hashing_requirements, provider_requirements},
    foundation::validation::identifier,
    policies::versioning::epoch::validate_revision,
};

use super::{constraints::DelegationConstraints, scope::DelegationScope};

pub struct DelegationRoot {
    pub(crate) principal: String,
    pub(crate) key_id: String,
    pub(crate) policy_revision: String,
    pub(crate) scope: DelegationScope,
    pub(crate) constraints: DelegationConstraints,
}

impl DelegationRoot {
    /// The caller supplies the root from independently authenticated Book policy.
    pub fn from_authority(
        principal: String,
        key_spki: &[u8],
        policy_revision: String,
        scope: DelegationScope,
        constraints: DelegationConstraints,
    ) -> Result<Self, StoreError> {
        identifier(&principal).map_err(|_| refused("invalid delegation principal"))?;
        validate_revision(&policy_revision)?;
        let key_id = hashing_requirements::public_key_id(&provider_requirements::verification_key(
            key_spki,
        )?);
        Ok(Self {
            principal,
            key_id,
            policy_revision,
            scope,
            constraints,
        })
    }

    pub fn scope(&self) -> &DelegationScope {
        &self.scope
    }
}

pub(crate) struct VerifiedLink {
    pub(crate) issuer: String,
    pub(crate) delegate: String,
    pub(crate) delegate_key: String,
    pub(crate) parent: Option<String>,
    pub(crate) digest: String,
    pub(crate) policy_revision: String,
    pub(crate) revocation_epoch: String,
    pub(crate) scope: DelegationScope,
    pub(crate) constraints: DelegationConstraints,
}

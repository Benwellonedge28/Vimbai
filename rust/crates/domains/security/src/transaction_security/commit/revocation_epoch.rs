//! Compile the delegation revocation set carried by the signed Book revision.

use std::collections::BTreeSet;

use serde::Deserialize;
use vimbai_store::StoreError;

use crate::{
    delegation::revocation::DelegationRevocations, key_policy::security_domains::KeyDomain,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DelegationRevocationDocument {
    epoch: String,
    revoked_grants: BTreeSet<String>,
    revoked_keys: BTreeSet<String>,
}

impl DelegationRevocationDocument {
    pub(crate) fn records(&self) -> [usize; 2] {
        [self.revoked_grants.len(), self.revoked_keys.len()]
    }

    pub(crate) fn into_authority(
        self,
        domain: KeyDomain,
    ) -> Result<DelegationRevocations, StoreError> {
        DelegationRevocations::from_authority(
            domain,
            self.epoch,
            self.revoked_grants,
            self.revoked_keys,
        )
    }
}

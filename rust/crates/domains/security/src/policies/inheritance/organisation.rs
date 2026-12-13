//! Decode organisation restrictions carried by the signed Book authority.

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::organisation_security::policy_scope;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OrganisationRestrictions<R> {
    pub(crate) organisation_id: String,
    pub(crate) rules: Vec<R>,
}

impl<R> OrganisationRestrictions<R> {
    pub(crate) fn check_owner(&self, owning: Option<&str>) -> Result<(), StoreError> {
        policy_scope::require_same_owner(&self.organisation_id, owning)?;
        if self.rules.is_empty() {
            return Err(refused("security.policy.empty_organisation_restrictions"));
        }
        Ok(())
    }
}

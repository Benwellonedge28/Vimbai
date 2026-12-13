//! Bind temporary acceptance of a failed control to exact evidence and approval.

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::domain_separation::DocumentPurpose,
    policies::versioning::epoch::validate_revision,
};

use super::{evidence::Scope, requirements::Requirement};

pub const EXCEPTION_KIND: &str = DocumentPurpose::ControlException.kind();

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Exception {
    #[serde(rename = "kind")]
    _kind: String,
    pub(crate) scope: Scope,
    justification_sha256: String,
    compensating_evidence_sha256: String,
    issued_at: u64,
    until: u64,
}

impl Exception {
    pub(crate) fn applies(
        &self,
        requirement: &Requirement,
        failed_artifact: &str,
        observed_at: u64,
        now: u64,
    ) -> Result<bool, StoreError> {
        let invalid = || refused("security.compliance.invalid_exception");
        validate_revision(&self.justification_sha256).map_err(|_| invalid())?;
        validate_revision(&self.compensating_evidence_sha256).map_err(|_| invalid())?;
        let Some(duration) = requirement.maximum_exception_duration else {
            return Err(invalid());
        };
        if self.scope.artifact_sha256 != failed_artifact
            || self.compensating_evidence_sha256 == failed_artifact
            || self.issued_at < observed_at
            || self.issued_at > now
            || self.until <= self.issued_at
            || self.until - self.issued_at > duration.get()
        {
            return Err(invalid());
        }
        Ok(now < self.until)
    }
}

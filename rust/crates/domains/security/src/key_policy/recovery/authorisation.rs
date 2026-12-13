//! Bind a qualified custodian quorum to one operation before opening a key provider.

use std::collections::BTreeSet;

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::domain_separation::DocumentPurpose, foundation::validation::identifier,
    key_policy::security_domains::KeyDomain, organisation_security::key_scope,
    policies::versioning::epoch::validate_revision,
    recovery::degraded_operation::RecoveryOperation,
    verification::evidence_verification::SignedLedgerCheckpoint,
};

use super::{threshold_policy::CustodyPolicy, verification};

pub const CUSTODY_GRANT_KIND: &str = DocumentPurpose::BackupKeyCustodyGrant.kind();

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum KeyUse {
    Seal,
    Verify,
    PlanSqlite,
    RestoreSqlite,
    PlanPostgres,
    RestorePostgres,
}

impl From<RecoveryOperation> for KeyUse {
    fn from(operation: RecoveryOperation) -> Self {
        match operation {
            RecoveryOperation::Seal => Self::Seal,
            RecoveryOperation::Verify => Self::Verify,
            RecoveryOperation::PlanSqlite => Self::PlanSqlite,
            RecoveryOperation::RestoreSqlite => Self::RestoreSqlite,
            RecoveryOperation::PlanPostgres => Self::PlanPostgres,
            RecoveryOperation::RestorePostgres => Self::RestorePostgres,
        }
    }
}

pub struct GrantScope<'a> {
    pub archive: &'a str,
    pub key_id: &'a str,
    pub recipient: &'a str,
    pub operation: KeyUse,
    pub destination: Option<&'a str>,
    pub checkpoint: &'a SignedLedgerCheckpoint,
}

pub struct AuthorisedRead {
    domain: KeyDomain,
    key_id: String,
    issued_at: u64,
    expires_at: u64,
}

impl AuthorisedRead {
    pub fn require_current(
        &self,
        domain: &KeyDomain,
        key_id: &str,
        now: u64,
    ) -> Result<(), StoreError> {
        if &self.domain != domain
            || self.key_id != key_id
            || now < self.issued_at
            || now >= self.expires_at
        {
            return Err(StoreError::Forbidden(
                "security.custody.key_authorisation_not_current".into(),
            ));
        }
        Ok(())
    }
}

impl CustodyPolicy {
    pub fn authorise(
        &self,
        scope: &GrantScope<'_>,
        grants: &[String],
        now: u64,
    ) -> Result<AuthorisedRead, StoreError> {
        self.require_count(grants.len())?;
        key_scope::require_same_book(&self.domain, scope.checkpoint.domain())?;
        if (scope.operation == KeyUse::Verify) != scope.destination.is_none() {
            return Err(refused("security.custody.scope_mismatch"));
        }
        scope.checkpoint.require_current(now)?;
        for id in [scope.archive, scope.key_id, scope.recipient] {
            identifier(id).map_err(|error| refused(error.code()))?;
        }
        if let Some(destination) = scope.destination {
            validate_revision(destination)?;
        }
        let mut seen = BTreeSet::new();
        let mut expires_at = scope.checkpoint.expires_at();
        for grant in grants {
            let (custodian, deadline) = verification::verify(grant, self, scope, now)?;
            if !seen.insert(custodian) {
                return Err(refused("security.custody.duplicate_grant"));
            }
            expires_at = expires_at.min(deadline);
        }
        Ok(AuthorisedRead {
            domain: self.domain.clone(),
            key_id: scope.key_id.to_owned(),
            issued_at: now,
            expires_at,
        })
    }
}

//! Freeze an independently configured Book-scoped roster and threshold.

use std::{
    collections::{BTreeMap, BTreeSet},
    num::{NonZeroU64, NonZeroUsize},
};

use serde_json::json;
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::key_policy::security_domains::KeyDomain;

use super::custodian_policy::Custodian;

pub struct CustodyPolicy {
    pub(super) domain: KeyDomain,
    pub(super) threshold: NonZeroUsize,
    pub(super) maximum_seconds: NonZeroU64,
    pub(super) document_bytes: NonZeroUsize,
    pub(super) roster: BTreeMap<String, Custodian>,
    digest: String,
}

impl CustodyPolicy {
    pub fn from_configuration(
        domain: KeyDomain,
        threshold: NonZeroUsize,
        maximum_seconds: NonZeroU64,
        document_bytes: NonZeroUsize,
        custodians: impl IntoIterator<Item = Custodian>,
    ) -> Result<Self, StoreError> {
        let mut identities = BTreeSet::new();
        let mut roster = BTreeMap::new();
        for member in custodians {
            if !identities.insert(member.identity.clone())
                || roster.insert(member.key_id.clone(), member).is_some()
            {
                return Err(refused("security.custody.duplicate_custodian"));
            }
        }
        if threshold.get() > roster.len() {
            return Err(refused(
                "security.custody.insufficient_configured_custodians",
            ));
        }
        let roster_binding: Vec<_> = roster.values().map(Custodian::binding).collect();
        let binding = json!([
            "vimbai.backup-key-custody-policy.v1",
            domain.book_id(),
            domain.organisation_id(),
            threshold,
            maximum_seconds,
            document_bytes,
            roster_binding,
        ]);
        let digest = sha256_hex(binding.to_string().as_bytes());
        Ok(Self {
            domain,
            threshold,
            maximum_seconds,
            document_bytes,
            roster,
            digest,
        })
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub(super) fn require_count(&self, count: usize) -> Result<(), StoreError> {
        if count < self.threshold.get() || count > self.roster.len() {
            return Err(StoreError::Forbidden(
                "security.custody.invalid_quorum_count".into(),
            ));
        }
        Ok(())
    }
}

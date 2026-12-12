//! Book-scoped public trust registry supplied by a trusted host.

use std::collections::BTreeMap;

use vimbai_store::{read::refused, StoreError};

use super::{
    lifecycle::{
        destruction_requirements::{self, RetentionInventory},
        rotation_requirements,
    },
    security_domains::KeyDomain,
    signing_keys::PublicationKey,
};

pub struct BookKeys {
    domain: KeyDomain,
    keys: BTreeMap<String, PublicationKey>,
}

impl BookKeys {
    pub fn from_trusted_configuration(
        domain: KeyDomain,
        keys: impl IntoIterator<Item = PublicationKey>,
    ) -> Result<Self, StoreError> {
        let mut indexed = BTreeMap::new();
        for key in keys {
            if indexed.insert(key.id().to_owned(), key).is_some() {
                return Err(refused("duplicate security publication key"));
            }
        }
        if indexed.is_empty() {
            return Err(refused("missing security publication key configuration"));
        }
        Ok(Self {
            domain,
            keys: indexed,
        })
    }

    pub fn domain(&self) -> &KeyDomain {
        &self.domain
    }

    /// Validate the declared rotation before replacing trusted host configuration.
    pub fn require_rotation(
        &self,
        previous_id: &str,
        successor_id: &str,
    ) -> Result<(), StoreError> {
        rotation_requirements::require_continuity(self.get(previous_id)?, self.get(successor_id)?)
    }

    /// Keep externally provisioned offline keys separate from policy publication keys.
    pub fn require_separate_offline_key(&self, spki_der: &[u8]) -> Result<(), StoreError> {
        super::provider_requirements::PublicationTrust::Book(self).require_separate_key(spki_der)
    }

    /// Keep external ledger attestations independent of the policy publisher.
    pub fn require_separate_checkpoint_key(&self, spki_der: &[u8]) -> Result<(), StoreError> {
        super::provider_requirements::PublicationTrust::Book(self)
            .require_independent_checkpoint_key(spki_der)
    }

    /// Check retention and active dependencies before removing a trust anchor.
    pub fn require_destruction_eligibility(
        &self,
        key_id: &str,
        inventory: RetentionInventory<'_>,
        now: u64,
    ) -> Result<(), StoreError> {
        destruction_requirements::require_eligible(self.get(key_id)?, inventory, now)
    }

    pub(super) fn key_ids(&self) -> impl Iterator<Item = &str> {
        self.keys.keys().map(String::as_str)
    }

    pub(super) fn contains(&self, id: &str) -> bool {
        self.keys.contains_key(id)
    }

    pub(super) fn get(&self, id: &str) -> Result<&PublicationKey, StoreError> {
        self.keys
            .get(id)
            .ok_or_else(|| refused("untrusted security publication key"))
    }
}

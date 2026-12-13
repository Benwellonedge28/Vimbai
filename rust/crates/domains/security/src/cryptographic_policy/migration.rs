//! Move live operations to an exact new suite and bound legacy evidence verification.

use std::num::NonZeroUsize;

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_document,
    key_policy::security_domains::KeyDomain,
    policies::versioning::epoch::{of_payload, validate_revision},
    resource_security::budgets::ByteBudget,
};

use super::{
    domain_separation::DocumentPurpose,
    post_quantum::{
        compatibility::{ProviderSuites, Suite},
        SignatureSuite,
    },
};

pub struct MigrationPolicy {
    previous: Suite,
    successor: Suite,
    cutover: u64,
    retain_legacy_until: u64,
}

impl MigrationPolicy {
    pub fn new(
        previous: Suite,
        successor: Suite,
        cutover: u64,
        retain_legacy_until: u64,
    ) -> Result<Self, StoreError> {
        if previous == successor
            || cutover == 0
            || retain_legacy_until < cutover
            || !successor.establishment.includes_post_quantum()
            || !successor.signature.includes_post_quantum()
        {
            return Err(refused("security.crypto.invalid_migration"));
        }
        Ok(Self {
            previous,
            successor,
            cutover,
            retain_legacy_until,
        })
    }

    pub fn required_live_suite(&self, now: u64) -> Suite {
        if now < self.cutover {
            self.previous
        } else {
            self.successor
        }
    }

    /// Match both properties of a live operation after the provider authenticates the channel.
    pub fn require_live_suite(
        &self,
        provider: &ProviderSuites<'_>,
        observed: Suite,
        now: u64,
    ) -> Result<(), StoreError> {
        provider.require(self.required_live_suite(now), observed)
    }

    /// Read a previously pinned ES256 document after cutover using the existing verifier.
    /// Both times and the exact revision pin come from the trusted evidence store.
    pub fn verify_retained_es256(
        &self,
        anchor: RetainedEvidence<'_>,
        public_key: &[u8],
        envelope: &Value,
        now: u64,
    ) -> Result<Value, StoreError> {
        let denied = || refused("security.crypto.legacy_evidence_not_admitted");
        if self.previous.signature != SignatureSuite::Es256
            || anchor.pinned_at >= self.cutover
            || now < self.cutover
            || now >= self.retain_legacy_until
        {
            return Err(denied());
        }
        validate_revision(anchor.revision).map_err(|_| denied())?;
        let payload = envelope["payload"].as_str().ok_or_else(denied)?;
        if !ByteBudget::new(anchor.maximum_payload_bytes).contains(payload.len())
            || of_payload(payload) != anchor.revision
        {
            return Err(denied());
        }
        let document = verify_document(public_key, envelope, anchor.purpose)?;
        let same_organisation = match anchor.domain.organisation_id() {
            Some(organisation) => document["organisation_id"].as_str() == Some(organisation),
            None => document.get("organisation_id").is_some_and(Value::is_null),
        };
        if document["book_id"].as_str() != Some(anchor.domain.book_id()) || !same_organisation {
            return Err(denied());
        }
        Ok(document)
    }
}

/// An independently retained pin scoped to one Book and one document purpose.
pub struct RetainedEvidence<'a> {
    pub domain: &'a KeyDomain,
    pub purpose: DocumentPurpose,
    pub revision: &'a str,
    pub pinned_at: u64,
    pub maximum_payload_bytes: NonZeroUsize,
}

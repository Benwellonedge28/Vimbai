//! Require a bounded, acyclic chain of linked and strictly attenuated grants.

use std::{collections::BTreeSet, num::NonZeroUsize};

use serde_json::json;
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::{
    offline_security::time::trusted_time_contract::TrustedTimeWindow,
    resource_security::cryptographic_cost,
};

use super::{
    attenuation::require_narrower,
    grants::{verify_link, SignedGrant},
    model::{DelegationRoot, VerifiedLink},
    revocation::DelegationRevocations,
};

pub struct ChainBudget {
    pub maximum_links: NonZeroUsize,
    pub maximum_envelope_bytes: NonZeroUsize,
    pub maximum_total_bytes: NonZeroUsize,
}

/// Counter a host must charge atomically when exercising this delegation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaLimit {
    pub id: String,
    pub maximum_operations: u64,
}

pub struct VerifiedChain {
    pub(crate) leaf: VerifiedLink,
    pub(crate) grants: Vec<String>,
    pub(crate) usage: Vec<QuotaLimit>,
    role_keys: Vec<(String, String)>,
}

impl VerifiedChain {
    pub fn leaf_digest(&self) -> &str {
        &self.leaf.digest
    }
    pub fn delegate(&self) -> &str {
        &self.leaf.delegate
    }
    pub fn grant_digests(&self) -> &[String] {
        &self.grants
    }

    pub(crate) fn require_current(
        &self,
        authority_revision: &str,
        revocations: &DelegationRevocations,
    ) -> Result<(), StoreError> {
        if self.leaf.policy_revision != authority_revision {
            return Err(StoreError::Forbidden(
                "delegation was verified under a different policy revision".into(),
            ));
        }
        for (grant, (issuer, delegate)) in self.grants.iter().zip(&self.role_keys) {
            revocations.require_current(
                self.leaf.scope.domain(),
                &self.leaf.revocation_epoch,
                issuer,
                delegate,
                grant,
            )?;
        }
        Ok(())
    }
}

pub fn verify_chain(
    root: &DelegationRoot,
    grants: &[SignedGrant<'_>],
    revocations: &DelegationRevocations,
    budget: &ChainBudget,
    time: TrustedTimeWindow,
) -> Result<VerifiedChain, StoreError> {
    let exhausted = || refused("delegation chain exceeds its work budget");
    if !cryptographic_cost::allows_batch(
        grants
            .iter()
            .map(|grant| (grant.envelope.len(), grant.issuer_spki.len())),
        budget.maximum_links,
        budget.maximum_envelope_bytes,
        budget.maximum_total_bytes,
    ) {
        return Err(exhausted());
    }
    root.constraints.window.require_current(time)?;
    let mut latest: Option<VerifiedLink> = None;
    let root_scope = root.scope.domain();
    let root_key = json!([
        "vimbai.delegation.root-quota.v1",
        root_scope.book_id(),
        root_scope.organisation_id(),
        root.principal,
        root.key_id,
        root.policy_revision,
    ]);
    let mut usage = vec![QuotaLimit {
        id: sha256_hex(root_key.to_string().as_bytes()),
        maximum_operations: root.constraints.maximum_operations.get(),
    }];
    let mut digests = Vec::with_capacity(grants.len());
    let mut role_keys = Vec::with_capacity(grants.len());
    let mut principals = BTreeSet::from([root.principal.clone()]);
    let mut keys = BTreeSet::from([root.key_id.clone()]);

    for grant in grants {
        let issuer = latest
            .as_ref()
            .map_or(root.principal.as_str(), |link| link.delegate.as_str());
        let key = latest
            .as_ref()
            .map_or(root.key_id.as_str(), |link| link.delegate_key.as_str());
        let parent = latest.as_ref().map(|link| link.digest.as_str());
        let scope = latest.as_ref().map_or(&root.scope, |link| &link.scope);
        let constraints = latest
            .as_ref()
            .map_or(root.constraints, |link| link.constraints);
        let next = verify_link(grant, key, budget.maximum_envelope_bytes)?;
        if next.issuer != issuer
            || next.parent.as_deref() != parent
            || next.policy_revision != root.policy_revision
            || !principals.insert(next.delegate.clone())
            || !keys.insert(next.delegate_key.clone())
        {
            return Err(refused(
                "delegation chain does not continue its verified parent",
            ));
        }
        require_narrower(scope, constraints, &next.scope, next.constraints)?;
        next.constraints.window.require_current(time)?;
        revocations.require_current(
            next.scope.domain(),
            &next.revocation_epoch,
            key,
            &next.delegate_key,
            &next.digest,
        )?;
        digests.push(next.digest.clone());
        usage.push(QuotaLimit {
            id: next.digest.clone(),
            maximum_operations: next.constraints.maximum_operations.get(),
        });
        role_keys.push((key.to_owned(), next.delegate_key.clone()));
        latest = Some(next);
    }
    let leaf = latest.ok_or_else(exhausted)?;
    Ok(VerifiedChain {
        leaf,
        grants: digests,
        usage,
        role_keys,
    })
}

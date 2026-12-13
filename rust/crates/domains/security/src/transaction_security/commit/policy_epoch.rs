//! Bind delegated journal roots and limits to an immutable signed authority revision.

use std::num::{NonZeroU64, NonZeroUsize};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::{
    delegation::{
        chains::ChainBudget, constraints::DelegationConstraints, expiration::DelegationWindow,
        model::DelegationRoot, revocation::DelegationRevocations, scope::DelegationScope,
    },
    key_policy::{provider_requirements::PublicationTrust, security_domains::KeyDomain},
};

use super::revocation_epoch::DelegationRevocationDocument;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct JournalDelegationDocument {
    root_principal: String,
    root_spki_der_base64: String,
    maximum_operations: NonZeroU64,
    remaining_hops: NonZeroU64,
    maximum_links: NonZeroUsize,
    maximum_grant_bytes: NonZeroUsize,
    maximum_chain_bytes: NonZeroUsize,
    maximum_proof_bytes: NonZeroUsize,
    challenge_seconds: NonZeroU64,
    revocations: DelegationRevocationDocument,
}

pub(crate) struct JournalDelegationPolicy {
    pub(crate) principal: String,
    pub(crate) root: DelegationRoot,
    pub(crate) revocations: DelegationRevocations,
    pub(crate) chain_budget: ChainBudget,
    pub(crate) proof_bytes: NonZeroUsize,
    pub(crate) challenge_seconds: NonZeroU64,
}

impl JournalDelegationDocument {
    pub(crate) fn records(&self) -> [usize; 3] {
        let [grants, keys] = self.revocations.records();
        [1, grants, keys]
    }

    pub(crate) fn compile(
        self,
        domain: KeyDomain,
        revision: &str,
        effective_at: u64,
        expires_at: u64,
        trust: PublicationTrust<'_>,
    ) -> Result<JournalDelegationPolicy, StoreError> {
        let spki = STANDARD
            .decode(self.root_spki_der_base64)
            .map_err(|_| refused("invalid delegation authority key"))?;
        trust.require_separate_key(&spki)?;
        let scope = DelegationScope::new(domain.clone(), None, vec!["journal:post".into()])?;
        let constraints = DelegationConstraints {
            window: DelegationWindow::new(effective_at, expires_at)?,
            maximum_operations: self.maximum_operations,
            remaining_hops: self.remaining_hops.get(),
        };
        let root = DelegationRoot::from_authority(
            self.root_principal.clone(),
            &spki,
            revision.to_owned(),
            scope,
            constraints,
        )?;
        Ok(JournalDelegationPolicy {
            principal: self.root_principal,
            root,
            revocations: self.revocations.into_authority(domain)?,
            chain_budget: ChainBudget {
                maximum_links: self.maximum_links,
                maximum_envelope_bytes: self.maximum_grant_bytes,
                maximum_total_bytes: self.maximum_chain_bytes,
            },
            proof_bytes: self.maximum_proof_bytes,
            challenge_seconds: self.challenge_seconds,
        })
    }
}

//! Admit a checkpoint only when its signature and independently retained pin agree.

use std::num::NonZeroUsize;

use serde::{Deserialize, Serialize};
use vimbai_store::{read::refused, StoreError};

use crate::{
    key_policy::{book_keys::BookKeys, security_domains::KeyDomain},
    policies::versioning::epoch::validate_revision,
};

use super::evidence_verification::{verify_signed_checkpoint, SignedLedgerCheckpoint};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerCheckpointPin {
    sequence: u64,
    digest: String,
}

impl LedgerCheckpointPin {
    pub fn checkpoint_sequence(&self) -> u64 {
        self.sequence
    }
    pub fn checkpoint_digest(&self) -> &str {
        &self.digest
    }

    pub(crate) fn from_verified_checkpoint(checkpoint: &SignedLedgerCheckpoint) -> Self {
        Self {
            sequence: checkpoint.sequence(),
            digest: checkpoint.digest().to_owned(),
        }
    }

    pub fn require_retained(&self, checkpoint: &SignedLedgerCheckpoint) -> Result<(), StoreError> {
        validate_revision(&self.digest)?;
        if self.sequence == 0
            || self.sequence != checkpoint.sequence()
            || self.digest != checkpoint.digest()
        {
            return Err(StoreError::Conflict(
                "ledger checkpoint does not match the retained pin".into(),
            ));
        }
        Ok(())
    }
}

pub struct RetainedLedgerCheckpoint {
    domain: KeyDomain,
    key: Vec<u8>,
    envelope: String,
    pin: LedgerCheckpointPin,
    budget: NonZeroUsize,
}

impl RetainedLedgerCheckpoint {
    pub fn from_host_configuration(
        keys: &BookKeys,
        spki_der: Vec<u8>,
        envelope: String,
        pin: LedgerCheckpointPin,
        budget: NonZeroUsize,
    ) -> Result<Self, StoreError> {
        keys.require_separate_checkpoint_key(&spki_der)?;
        validate_revision(&pin.digest)?;
        if pin.sequence == 0 || envelope.len() > budget.get() {
            return Err(refused("invalid retained ledger checkpoint configuration"));
        }
        Ok(Self {
            domain: keys.domain().clone(),
            key: spki_der,
            envelope,
            pin,
            budget,
        })
    }

    pub fn verify(
        &self,
        context: &crate::context::builder::SecurityContext,
        now: u64,
    ) -> Result<SignedLedgerCheckpoint, StoreError> {
        self.domain.require_context(context)?;
        let checkpoint =
            verify_signed_checkpoint(&self.domain, &self.key, &self.envelope, self.budget, now)?;
        self.pin.require_retained(&checkpoint)?;
        Ok(checkpoint)
    }
}

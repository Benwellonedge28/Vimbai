//! Verify policy revision checkpoints signed by an independently trusted authority.

use std::num::NonZeroUsize;

use serde::Deserialize;
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    context::builder::SecurityContext,
    cryptographic_policy::{domain_separation::DocumentPurpose, hashing_requirements},
    policies::versioning::epoch::validate_revision,
};

use super::verification::verify_document;

pub const CHECKPOINT_KIND: &str = DocumentPurpose::BookAuthorityCheckpoint.kind();

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    kind: String,
    book_id: String,
    organisation_id: Option<String>,
    sequence: u64,
    previous_checkpoint: Option<String>,
    authority_revision: String,
    issued_at: u64,
    expires_at: u64,
}

/// The consuming host retains this anchor outside the Book snapshot store.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckpointAnchor {
    sequence: u64,
    digest: String,
}

impl CheckpointAnchor {
    pub fn from_trusted_state(sequence: u64, digest: String) -> Result<Self, StoreError> {
        validate_revision(&digest)?;
        if sequence == 0 {
            return Err(refused("checkpoint sequence must be positive"));
        }
        Ok(Self { sequence, digest })
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }
}

pub struct VerifiedCheckpoint {
    anchor: CheckpointAnchor,
    revision: String,
    expires_at: u64,
}

impl VerifiedCheckpoint {
    pub fn anchor(&self) -> &CheckpointAnchor {
        &self.anchor
    }

    pub fn revision(&self) -> &str {
        &self.revision
    }

    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
}

/// Verify one checkpoint against a separately configured key and the previously
/// retained anchor. Persist the returned anchor before treating advancement as durable.
pub fn verify_checkpoint(
    envelope: &str,
    trusted_public_key: &[u8],
    context: &SecurityContext,
    prior: Option<&CheckpointAnchor>,
    max_envelope_bytes: NonZeroUsize,
    now: u64,
) -> Result<VerifiedCheckpoint, StoreError> {
    if envelope.len() > max_envelope_bytes.get() {
        return Err(refused("authority checkpoint exceeds its byte budget"));
    }
    let invalid = || refused("invalid signed authority checkpoint");
    context
        .require_current(i64::try_from(now).map_err(|_| invalid())?)
        .map_err(|_| invalid())?;
    let envelope: Value = serde_json::from_str(envelope).map_err(|_| invalid())?;
    verify_document(
        trusted_public_key,
        &envelope,
        DocumentPurpose::BookAuthorityCheckpoint,
    )?;
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let document: Document = serde_json::from_str(payload).map_err(|_| invalid())?;
    if document.kind != CHECKPOINT_KIND
        || document.sequence == 0
        || document.issued_at > now
        || document.expires_at <= now
        || document.issued_at >= document.expires_at
        || document.book_id != context.scope().book_id
        || document.organisation_id.as_deref() != context.organisation().id()
    {
        return Err(invalid());
    }
    validate_revision(&document.authority_revision)?;
    if let Some(previous) = &document.previous_checkpoint {
        validate_revision(previous)?;
    }
    let anchor = CheckpointAnchor {
        sequence: document.sequence,
        digest: hashing_requirements::signed_payload_revision(payload),
    };
    let consistent = match prior {
        None => document.sequence == 1 && document.previous_checkpoint.is_none(),
        Some(prior) if prior == &anchor => true,
        Some(prior) => {
            prior.sequence.checked_add(1) == Some(document.sequence)
                && document.previous_checkpoint.as_deref() == Some(prior.digest.as_str())
        }
    };
    if !consistent {
        return Err(StoreError::Conflict(
            "authority checkpoint does not follow the retained anchor".into(),
        ));
    }
    Ok(VerifiedCheckpoint {
        anchor,
        revision: document.authority_revision,
        expires_at: document.expires_at,
    })
}

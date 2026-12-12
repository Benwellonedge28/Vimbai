//! Select a key by its pinned identity without consulting document-supplied key material.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification,
    cryptographic_policy::{
        assurance_levels::KeyUse, domain_separation::DocumentPurpose, hashing_requirements,
        provider_requirements,
    },
};

use super::book_keys::BookKeys;

/// Legacy single-key configurations retain their existing lifetime semantics.
#[derive(Clone, Copy)]
pub(crate) enum PublicationTrust<'a> {
    SingleKey(&'a [u8]),
    Book(&'a BookKeys),
}

pub(crate) struct KeyDeadlines {
    pub(crate) publication: Option<u64>,
    pub(crate) verification: Option<u64>,
}

impl PublicationTrust<'_> {
    pub(crate) fn require_independent_checkpoint_key(
        self,
        spki_der: &[u8],
    ) -> Result<(), StoreError> {
        self.require_separate_key(spki_der)
            .map_err(|_| refused("authority checkpoint requires an independent verification key"))
    }

    pub(crate) fn require_separate_key(self, spki_der: &[u8]) -> Result<(), StoreError> {
        let external = provider_requirements::verification_key(spki_der)?;
        let external_id = hashing_requirements::public_key_id(&external);
        let reused = match self {
            Self::SingleKey(publication) => {
                let publication = provider_requirements::verification_key(publication)?;
                external_id == hashing_requirements::public_key_id(&publication)
            }
            Self::Book(keys) => keys.contains(&external_id),
        };
        if reused {
            return Err(refused(
                "security document requires a key separate from policy publication",
            ));
        }
        Ok(())
    }

    pub(crate) fn verify(
        self,
        envelope: &Value,
        now: u64,
        operation: KeyUse,
    ) -> Result<KeyDeadlines, StoreError> {
        let purpose = DocumentPurpose::BookPublication;
        match self {
            Self::SingleKey(key) => {
                verification::verify_document(key, envelope, purpose)?;
                Ok(KeyDeadlines {
                    publication: None,
                    verification: None,
                })
            }
            Self::Book(keys) => {
                let id = envelope["key_id"]
                    .as_str()
                    .ok_or_else(|| refused("missing publication key identifier"))?;
                let key = keys.get(id)?;
                let document =
                    verification::verify_with_key(key.verifying_key(), envelope, purpose)?;
                let effective_at = document["effective_at"]
                    .as_u64()
                    .ok_or_else(|| refused("invalid publication effective time"))?;
                if effective_at > now
                    || !key.may_verify(effective_at, now)
                    || (operation == KeyUse::Publish && now >= key.publication_deadline())
                {
                    return Err(refused("publication key is outside its permitted lifetime"));
                }
                Ok(KeyDeadlines {
                    publication: Some(key.publication_deadline()),
                    verification: Some(key.verification_deadline()),
                })
            }
        }
    }
}

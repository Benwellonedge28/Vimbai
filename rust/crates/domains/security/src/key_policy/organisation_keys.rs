//! Resolve organisation-managed publication keys without sharing them across Books.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_store::{read::refused, StoreError};

use crate::{foundation::validation::identifier, organisation_security::key_scope};

use super::{book_keys::BookKeys, security_domains::KeyDomain};

pub struct OrganisationKeys {
    organisation: String,
    books: BTreeMap<String, BookKeys>,
}

impl OrganisationKeys {
    pub fn from_trusted_configuration(
        organisation: String,
        books: impl IntoIterator<Item = BookKeys>,
    ) -> Result<Self, StoreError> {
        identifier(&organisation).map_err(|error| refused(error.code()))?;
        let mut indexed = BTreeMap::new();
        let mut fingerprints = BTreeSet::new();
        for keys in books {
            key_scope::require_organisation(keys.domain(), &organisation)?;
            for id in keys.key_ids() {
                if !fingerprints.insert(id.to_owned()) {
                    return Err(refused("security.keys.publication_key_shared_across_books"));
                }
            }
            if indexed
                .insert(keys.domain().book_id().to_owned(), keys)
                .is_some()
            {
                return Err(refused("security.keys.duplicate_book_key_configuration"));
            }
        }
        if indexed.is_empty() {
            return Err(refused("security.keys.missing_book_key_configuration"));
        }
        Ok(Self {
            organisation,
            books: indexed,
        })
    }

    pub fn for_book(&self, admitted: &KeyDomain) -> Result<&BookKeys, StoreError> {
        key_scope::require_organisation(admitted, &self.organisation)?;
        let keys = self
            .books
            .get(admitted.book_id())
            .ok_or(StoreError::NotFound)?;
        key_scope::require_same_book(keys.domain(), admitted)?;
        Ok(keys)
    }
}

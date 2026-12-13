//! Bind recovery metadata to the exact scoped dump and verified journal head.

use serde::{Deserialize, Serialize};
use vimbai_common::hash::sha256_hex;
use vimbai_store::{dump::Dump, read::refused, StoreError};

use crate::{
    foundation::validation::identifier, key_policy::security_domains::KeyDomain,
    verification::transaction_verification::LedgerPrefix,
};

pub(super) const ARCHIVE_KIND: &str = "vimbai.ledger-recovery-archive.v1";

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    kind: String,
    book_id: String,
    organisation_id: Option<String>,
    archive_id: String,
    bytes: usize,
    records: usize,
    edges: usize,
    dump_sha256: String,
    prefix: LedgerPrefix,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sealed_at: Option<u64>,
}

impl Manifest {
    pub(crate) fn new(
        domain: &KeyDomain,
        archive_id: &str,
        encoded: &str,
        dump: &Dump,
        prefix: LedgerPrefix,
        sealed_at: Option<u64>,
    ) -> Result<Self, StoreError> {
        identifier(archive_id).map_err(|error| refused(error.code()))?;
        if sealed_at == Some(0) {
            return Err(refused("invalid recovery seal time"));
        }
        Ok(Self {
            kind: ARCHIVE_KIND.to_owned(),
            book_id: domain.book_id().to_owned(),
            organisation_id: domain.organisation_id().map(str::to_owned),
            archive_id: archive_id.to_owned(),
            bytes: encoded.len(),
            records: dump.records.len(),
            edges: dump.edges.len(),
            dump_sha256: sha256_hex(encoded.as_bytes()),
            prefix,
            sealed_at,
        })
    }

    pub fn book_id(&self) -> &str {
        &self.book_id
    }
    pub fn organisation_id(&self) -> Option<&str> {
        self.organisation_id.as_deref()
    }
    pub fn archive_id(&self) -> &str {
        &self.archive_id
    }
    pub fn dump_sha256(&self) -> &str {
        &self.dump_sha256
    }
    pub fn prefix(&self) -> &LedgerPrefix {
        &self.prefix
    }
    pub fn sealed_at(&self) -> Option<u64> {
        self.sealed_at
    }

    pub(super) fn require_dump(
        &self,
        domain: &KeyDomain,
        archive_id: &str,
        encoded: &str,
        dump: &Dump,
    ) -> Result<(), StoreError> {
        if self.kind != ARCHIVE_KIND
            || self.book_id != domain.book_id()
            || self.organisation_id.as_deref() != domain.organisation_id()
            || self.archive_id != archive_id
            || self.bytes != encoded.len()
            || self.records != dump.records.len()
            || self.edges != dump.edges.len()
            || self.dump_sha256 != sha256_hex(encoded.as_bytes())
        {
            return Err(StoreError::Conflict(
                "ledger recovery manifest and dump do not match".into(),
            ));
        }
        self.prefix.validate()
    }
}

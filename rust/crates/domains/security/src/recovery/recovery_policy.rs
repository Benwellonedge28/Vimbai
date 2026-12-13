//! Identify the exact isolated destination that the host authorised for recovery.

use std::path::Path;

use serde::Serialize;
use serde_json::json;
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PublicationTarget {
    provider: &'static str,
    destination_sha256: String,
}

impl PublicationTarget {
    pub fn archive(file: &Path) -> Result<Self, StoreError> {
        Ok(Self::from_parts(
            "sealed-archive",
            json!([trusted_path(file)?]),
        ))
    }

    pub fn sqlite(directory: &Path) -> Result<Self, StoreError> {
        let canonical = trusted_path(directory)?;
        Ok(Self::from_parts("sqlite", json!([canonical])))
    }

    pub fn postgres(
        socket: &Path,
        database: &str,
        principal: &str,
        schema: &str,
    ) -> Result<Self, StoreError> {
        let canonical = trusted_path(socket)?;
        if [database, principal, schema]
            .iter()
            .any(|name| name.is_empty() || name.chars().any(char::is_control))
        {
            return Err(refused(
                "invalid isolated PostgreSQL recovery target identity",
            ));
        }
        Ok(Self::from_parts(
            "postgresql",
            json!([canonical, database, principal, schema]),
        ))
    }

    fn from_parts(provider: &'static str, identity: serde_json::Value) -> Self {
        let binding = json!(["vimbai.ledger-recovery-destination.v1", provider, identity]);
        Self {
            provider,
            destination_sha256: sha256_hex(binding.to_string().as_bytes()),
        }
    }

    pub fn provider(&self) -> &str {
        self.provider
    }
    pub fn digest(&self) -> &str {
        &self.destination_sha256
    }
}

fn trusted_path(path: &Path) -> Result<&str, StoreError> {
    path.to_str()
        .filter(|text| path.is_absolute() && !text.chars().any(char::is_control))
        .ok_or_else(|| refused("recovery destination requires an absolute UTF-8 path"))
}

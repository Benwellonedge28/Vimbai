//! Authenticate and decode the exact archive selected by the operator.

use std::num::NonZeroUsize;

use p256::elliptic_curve::zeroize::Zeroizing;
use serde::{Deserialize, Serialize};
use vimbai_store::{dump::Dump, read::refused, StoreError};

use super::{
    encryption_requirements::BookBackupKey, integrity_requirements, manifest_requirements::Manifest,
};

#[derive(Serialize)]
struct SealInput<'a> {
    manifest: &'a Manifest,
    dump: &'a str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenInput {
    manifest: Manifest,
    dump: String,
}

pub(crate) fn seal_dump(
    key: &BookBackupKey,
    manifest: &Manifest,
    dump: &str,
    budget: NonZeroUsize,
) -> Result<String, StoreError> {
    let data = serde_json::to_vec(&SealInput { manifest, dump })
        .map_err(|_| refused("ledger recovery dump cannot be encoded"))?;
    integrity_requirements::seal(key, manifest.archive_id(), Zeroizing::new(data), budget)
}

pub(crate) fn open_dump(
    key: &BookBackupKey,
    archive: &str,
    encoded: &str,
    budget: NonZeroUsize,
) -> Result<(Manifest, Dump), StoreError> {
    let bytes = integrity_requirements::open(key, archive, encoded, budget)?;
    let input: OpenInput = serde_json::from_slice(&bytes)
        .map_err(|_| refused("invalid authenticated ledger recovery content"))?;
    let text = Zeroizing::new(input.dump);
    let dump = Dump::from_text(&text)?;
    input
        .manifest
        .require_dump(key.domain(), archive, &text, &dump)?;
    Ok((input.manifest, dump))
}

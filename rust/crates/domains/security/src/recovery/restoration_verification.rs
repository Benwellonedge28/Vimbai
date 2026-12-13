//! Verify archive data against the externally retained journal checkpoint before staging it.

use p256::elliptic_curve::zeroize::Zeroizing;
use serde_json::Value;
use vimbai_store::{
    dump::Dump,
    read::{field, refused},
    StoreError,
};

use crate::{
    book_security,
    data_protection::backup::{
        encryption_requirements::BookBackupKey, manifest_requirements::Manifest,
        restoration_requirements,
    },
    verification::{
        evidence_verification::SignedLedgerCheckpoint, invariants,
        policy_verification::LedgerCheckpointPin, transaction_verification::LedgerPrefix,
    },
};

use super::{
    backup_requirements::{self, RecoveryLimits},
    ledger_requirements,
};

pub struct RecoveryTrust<'a> {
    pub key: &'a BookBackupKey,
    pub archive_id: &'a str,
    pub checkpoint: &'a SignedLedgerCheckpoint,
    pub pin: &'a LedgerCheckpointPin,
    pub limits: &'a RecoveryLimits,
    pub now: u64,
}

/// A verified recovery package binds its archive to the independently checked ledger checkpoint.
pub struct VerifiedRecovery {
    pub(super) dump: Dump,
    pub(super) manifest: Manifest,
    pub(super) checkpoint_digest: String,
    pub(super) checkpoint_expires_at: u64,
    pub(super) checkpoint_issued_at: u64,
    pub(super) checkpoint_signer: String,
}

impl VerifiedRecovery {
    pub fn sealed_at(&self) -> Option<u64> {
        self.manifest.sealed_at()
    }
}

fn require_trust(trust: &RecoveryTrust<'_>) -> Result<(), StoreError> {
    backup_requirements::require_archive_identity(trust.key.domain(), trust.archive_id)?;
    book_security::backup_requirements::require_book_recovery(
        trust.key.domain(),
        trust.checkpoint,
        trust.pin,
        trust.now,
    )
}

fn verify_prefix(
    journal: Vec<Value>,
    checkpoint: &SignedLedgerCheckpoint,
    check: impl FnOnce(Vec<Value>, usize) -> Result<(Value, Option<String>), StoreError>,
) -> Result<LedgerPrefix, StoreError> {
    let count = journal.len();
    let required = usize::try_from(checkpoint.prefix().entries())
        .map_err(|_| refused("checkpoint exceeds journal capacity"))?;
    if required > count {
        return Err(StoreError::Conflict(
            "recovery ledger predates the retained checkpoint".into(),
        ));
    }
    let (report, observed) = check(journal, required)?;
    if !invariants::verification_complete(&report, count)?
        || report["valid"].as_bool() != Some(true)
    {
        return Err(StoreError::Conflict(
            "recovery ledger did not pass full verification".into(),
        ));
    }
    let observed = observed.ok_or_else(|| {
        StoreError::Conflict("recovery ledger is missing its checkpoint prefix".into())
    })?;
    checkpoint
        .prefix()
        .require_match(&LedgerPrefix::from_verified_walk(
            checkpoint.prefix().entries(),
            observed,
        )?)?;
    let count =
        u64::try_from(count).map_err(|_| refused("journal count exceeds manifest capacity"))?;
    LedgerPrefix::from_verified_walk(count, field(&report, "head_hash").to_owned())
}

pub fn seal_ledger(
    trust: &RecoveryTrust<'_>,
    source: Dump,
    check: impl FnOnce(Vec<Value>, usize) -> Result<(Value, Option<String>), StoreError>,
) -> Result<String, StoreError> {
    seal(trust, source, check, None)
}

/// Seal with an authenticated timestamp for deployments that enforce archive age.
pub fn seal_ledger_with_time(
    trust: &RecoveryTrust<'_>,
    source: Dump,
    check: impl FnOnce(Vec<Value>, usize) -> Result<(Value, Option<String>), StoreError>,
) -> Result<String, StoreError> {
    seal(trust, source, check, Some(trust.now))
}

fn seal(
    trust: &RecoveryTrust<'_>,
    source: Dump,
    check: impl FnOnce(Vec<Value>, usize) -> Result<(Value, Option<String>), StoreError>,
    sealed_at: Option<u64>,
) -> Result<String, StoreError> {
    require_trust(trust)?;
    let (dump, journal) =
        ledger_requirements::ledger_dump(source, trust.key.domain(), trust.limits, false)?;
    let prefix = verify_prefix(journal, trust.checkpoint, check)?;
    let bytes = Zeroizing::new(dump.to_text());
    let manifest = Manifest::new(
        trust.key.domain(),
        trust.archive_id,
        &bytes,
        &dump,
        prefix,
        sealed_at,
    )?;
    restoration_requirements::seal_dump(trust.key, &manifest, &bytes, trust.limits.document_bytes)
}

pub fn verify_ledger(
    trust: &RecoveryTrust<'_>,
    archive: &str,
    check: impl FnOnce(Vec<Value>, usize) -> Result<(Value, Option<String>), StoreError>,
) -> Result<VerifiedRecovery, StoreError> {
    require_trust(trust)?;
    let (manifest, source) = restoration_requirements::open_dump(
        trust.key,
        trust.archive_id,
        archive,
        trust.limits.document_bytes,
    )?;
    let (dump, journal) =
        ledger_requirements::ledger_dump(source, trust.key.domain(), trust.limits, true)?;
    let prefix = verify_prefix(journal, trust.checkpoint, check)?;
    manifest.prefix().require_match(&prefix)?;
    Ok(VerifiedRecovery {
        dump,
        manifest,
        checkpoint_digest: trust.checkpoint.digest().to_owned(),
        checkpoint_expires_at: trust.checkpoint.expires_at(),
        checkpoint_issued_at: trust.checkpoint.issued_at(),
        checkpoint_signer: trust.checkpoint.key_id().to_owned(),
    })
}

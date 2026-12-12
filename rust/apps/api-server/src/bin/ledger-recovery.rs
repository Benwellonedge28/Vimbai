//! Operator-only sealed ledger recovery into isolated SQLite or PostgreSQL storage.
#![forbid(unsafe_code)]

use std::{
    env,
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    num::{NonZeroU64, NonZeroUsize},
    path::{Path, PathBuf},
    process::ExitCode,
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use security_services::{
    data_protection::{
        export_policy::RecoveryProtection,
        memory::{diagnostic_redaction, secret_exposure_policy, zeroisation_requirements},
    },
    key_policy::{
        backup_keys::{import_book_backup_key, import_book_backup_key_authorised},
        recovery::{
            authorisation::GrantScope, custodian_policy::Custodian, threshold_policy::CustodyPolicy,
        },
        security_domains::KeyDomain,
    },
    recovery::{
        activation::{approval_candidate, VerifiedActivation},
        authorisation::RequiredApproval,
        backup_requirements::RecoveryLimits,
        degraded_operation::RecoveryOperation,
        evidence::RecoveryEvidence,
        policy_requirements::PublicationPolicy,
        recovery_policy::PublicationTarget,
        restoration_verification::{
            seal_ledger, seal_ledger_with_time, verify_ledger, RecoveryTrust,
        },
    },
    resource_security::{admission_control::read_complete, budgets::ByteBudget},
    verification::{
        evidence_verification::verify_signed_checkpoint, policy_verification::LedgerCheckpointPin,
    },
};
use serde::Deserialize;
use serde_json::Value;
use store::{dump::Dump, StoreError};

mod ledger_recovery_activation;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    book_id: String,
    organisation_id: Option<String>,
    archive_id: String,
    backup_key_id: String,
    backup_key_file: PathBuf,
    checkpoint_spki_der_base64: String,
    checkpoint_envelope_file: PathBuf,
    checkpoint_pin: LedgerCheckpointPin,
    records: NonZeroUsize,
    decimal_digits: NonZeroUsize,
    postgres_target: Option<PostgresTarget>,
    activation_approval: Option<ApprovalConfiguration>,
    protection: Option<RecoveryProtection>,
    key_custody: Option<KeyCustodyConfiguration>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyCustodyConfiguration {
    recipient: String,
    threshold: NonZeroUsize,
    maximum_seconds: NonZeroU64,
    grant_document_bytes: NonZeroUsize,
    custodians: Vec<CustodianConfiguration>,
    grant_files: Vec<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CustodianConfiguration {
    id: String,
    spki_der_base64: String,
    not_before: u64,
    verify_until: u64,
    revoked_at: Option<u64>,
}

impl KeyCustodyConfiguration {
    fn policy(&self, domain: &KeyDomain) -> Result<CustodyPolicy, StoreError> {
        if self.grant_files.len() < self.threshold.get()
            || self.grant_files.len() > self.custodians.len()
        {
            return Err(StoreError::Forbidden(
                "security.custody.invalid_quorum_count".into(),
            ));
        }
        let custodians = self
            .custodians
            .iter()
            .map(|configured| {
                let spki = STANDARD
                    .decode(&configured.spki_der_base64)
                    .map_err(|_| store::read::refused("security.custody.invalid_custodian_key"))?;
                Custodian::from_provider(
                    configured.id.clone(),
                    &spki,
                    configured.not_before,
                    configured.verify_until,
                    configured.revoked_at,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        CustodyPolicy::from_configuration(
            domain.clone(),
            self.threshold,
            self.maximum_seconds,
            self.grant_document_bytes,
            custodians,
        )
    }

    fn grants(&self, outer_limit: NonZeroUsize) -> Result<Vec<String>, Box<dyn Error>> {
        let limit = ByteBudget::new(self.grant_document_bytes.min(outer_limit));
        self.grant_files
            .iter()
            .map(|path| Ok(String::from_utf8(read_complete(File::open(path)?, limit)?)?))
            .collect()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PostgresTarget {
    socket_directory: PathBuf,
    database: String,
    user: String,
    schema: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApprovalConfiguration {
    spki_der_base64: String,
    envelope_file: PathBuf,
}

fn isolated_path(path: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let name = path
        .file_name()
        .ok_or("missing isolated recovery directory name")?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    Ok(fs::canonicalize(parent)?.join(name))
}

fn allowed_activation(
    recovery: security_services::recovery::restoration_verification::VerifiedRecovery,
    target: PublicationTarget,
    approval: Option<ApprovalConfiguration>,
    budget: NonZeroUsize,
) -> Result<VerifiedActivation, Box<dyn Error>> {
    if let Some(approval) = approval {
        let der = STANDARD.decode(approval.spki_der_base64)?;
        let envelope = String::from_utf8(read_complete(
            File::open(approval.envelope_file)?,
            ByteBudget::new(budget),
        )?)?;
        let policy = PublicationPolicy::RequireIndependentApproval(RequiredApproval {
            spki_der: &der,
            envelope: &envelope,
            max_bytes: budget,
        });
        return Ok(VerifiedActivation::prepare(recovery, target, policy)?);
    }
    Ok(VerifiedActivation::prepare(
        recovery,
        target,
        PublicationPolicy::Operator,
    )?)
}

fn check_journal(
    journal: Vec<Value>,
    position: usize,
) -> Result<(Value, Option<String>), StoreError> {
    for entry in &journal {
        accounting::ledger_book::protected_journal_amount(entry).map_err(|_| {
            StoreError::Conflict("recovery ledger contains an invalid exact journal".into())
        })?;
    }
    Ok(accounting::ledger_book::verify_journal_snapshot_at(
        journal,
        Some(position),
    ))
}

fn run() -> Result<(), Box<dyn Error>> {
    const USAGE: &str = "usage: ledger-recovery seal|verify|plan-sqlite|restore|plan-postgres|restore-postgres TRUST.json MAX_DOCUMENT_BYTES INPUT [OUTPUT]";
    let mut arguments = env::args_os().skip(1);
    let operation = arguments.next().ok_or(USAGE)?;
    let config_path = arguments.next().ok_or(USAGE)?;
    let document_bytes = arguments
        .next()
        .and_then(|raw| raw.into_string().ok())
        .ok_or(USAGE)?
        .parse::<NonZeroUsize>()?;
    let input_path = arguments.next().ok_or(USAGE)?;
    let output = arguments.next();
    if arguments.next().is_some() {
        return Err(USAGE.into());
    }
    let operation = RecoveryOperation::parse(operation.to_str().ok_or(USAGE)?, output.is_some())?;

    let budget = ByteBudget::new(document_bytes);
    let configuration = File::open(config_path)?;
    secret_exposure_policy::require_controlled_configuration(&configuration)?;
    let config: Configuration = serde_json::from_slice(&read_complete(configuration, budget)?)?;
    let domain = KeyDomain::new(config.book_id, config.organisation_id)?;
    let protection = config.protection.as_ref();
    if let Some(protection) = protection {
        protection.require_processing(&domain, operation)?;
    }
    let destination = match operation {
        RecoveryOperation::Seal => {
            let path = isolated_path(Path::new(output.as_ref().ok_or(USAGE)?))?;
            let target = PublicationTarget::archive(&path)?;
            Some((path, target))
        }
        RecoveryOperation::PlanSqlite | RecoveryOperation::RestoreSqlite => {
            let path = isolated_path(Path::new(output.as_ref().ok_or(USAGE)?))?;
            let target = PublicationTarget::sqlite(&path)?;
            Some((path, target))
        }
        RecoveryOperation::PlanPostgres | RecoveryOperation::RestorePostgres => {
            let cfg = config
                .postgres_target
                .as_ref()
                .ok_or("PostgreSQL recovery destination is missing from trusted configuration")?;
            let socket = fs::canonicalize(&cfg.socket_directory)?;
            let target =
                PublicationTarget::postgres(&socket, &cfg.database, &cfg.user, &cfg.schema)?;
            Some((socket, target))
        }
        RecoveryOperation::Verify => None,
    };
    if let (Some(protection), Some((_, target))) = (protection, &destination) {
        protection.require_destination(operation, target.digest())?;
    }
    let signed = String::from_utf8(read_complete(
        File::open(config.checkpoint_envelope_file)?,
        budget,
    )?)?;
    let now = common::clock::unix_seconds().ok_or("ledger recovery clock unavailable")?;
    let public = STANDARD.decode(config.checkpoint_spki_der_base64)?;
    let checkpoint = verify_signed_checkpoint(&domain, &public, &signed, document_bytes, now)?;
    config.checkpoint_pin.require_retained(&checkpoint)?;
    let key = if let Some(custody) = &config.key_custody {
        let policy = custody.policy(&domain)?;
        let grants = custody.grants(document_bytes)?;
        let grant_scope = GrantScope {
            archive: &config.archive_id,
            key_id: &config.backup_key_id,
            recipient: &custody.recipient,
            operation: operation.into(),
            destination: destination.as_ref().map(|(_, target)| target.digest()),
            checkpoint: &checkpoint,
        };
        let permit = policy.authorise(&grant_scope, &grants, now)?;
        import_book_backup_key_authorised(domain.clone(), config.backup_key_id, &permit, || {
            File::open(&config.backup_key_file)
                .map_err(|_| StoreError::Graph("security.custody.key_provider_unavailable".into()))
        })?
    } else {
        import_book_backup_key(
            domain.clone(),
            config.backup_key_id,
            File::open(config.backup_key_file)?,
        )?
    };
    let limits = RecoveryLimits {
        document_bytes,
        records: config.records,
        decimal_digits: config.decimal_digits,
    };
    let trust = RecoveryTrust {
        key: &key,
        archive_id: &config.archive_id,
        checkpoint: &checkpoint,
        pin: &config.checkpoint_pin,
        limits: &limits,
        now,
    };

    let input = zeroisation_requirements::read_sensitive(File::open(input_path)?, budget)?;
    let input = std::str::from_utf8(&input)?;
    if operation == RecoveryOperation::Seal {
        let (destination, _) = destination.as_ref().ok_or(USAGE)?;
        if let Some(protection) = protection {
            protection.require_archive_age(Some(now), now)?;
        }
        let dump = Dump::from_text(input)?;
        let archive = if protection.is_some() {
            seal_ledger_with_time(&trust, dump, check_journal)?
        } else {
            seal_ledger(&trust, dump, check_journal)?
        };
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(destination)?;
        file.write_all(archive.as_bytes())?;
        file.sync_all()?;
        return Ok(());
    }
    let recovery = verify_ledger(&trust, input, check_journal)?;
    if let Some(protection) = protection {
        protection.require_archive_age(recovery.sealed_at(), now)?;
    }
    let result = match operation {
        RecoveryOperation::Verify => serde_json::to_value(RecoveryEvidence::verified(&recovery)?)?,
        RecoveryOperation::PlanSqlite | RecoveryOperation::RestoreSqlite => {
            let (directory, target) = destination.as_ref().ok_or(USAGE)?;
            if operation == RecoveryOperation::PlanSqlite {
                approval_candidate(&recovery, target)?
            } else {
                let activation = allowed_activation(
                    recovery,
                    target.clone(),
                    config.activation_approval,
                    document_bytes,
                )?;
                let evidence =
                    ledger_recovery_activation::publish_isolated_sqlite(activation, directory)?;
                serde_json::to_value(evidence)?
            }
        }
        RecoveryOperation::PlanPostgres | RecoveryOperation::RestorePostgres => {
            let config_target = config
                .postgres_target
                .as_ref()
                .ok_or("PostgreSQL recovery destination is missing from trusted configuration")?;
            let (socket, target) = destination.as_ref().ok_or(USAGE)?;
            if operation == RecoveryOperation::PlanPostgres {
                approval_candidate(&recovery, target)?
            } else {
                let activation = allowed_activation(
                    recovery,
                    target.clone(),
                    config.activation_approval,
                    document_bytes,
                )?;
                let provider_target = store::postgres::isolated_recovery::RecoveryDestination {
                    socket_directory: socket,
                    database: &config_target.database,
                    user: &config_target.user,
                    schema: &config_target.schema,
                };
                ledger_recovery_activation::publish_isolated_postgres(activation, provider_target)?
            }
        }
        RecoveryOperation::Seal => return Err(USAGE.into()),
    };
    let result = match protection {
        Some(protection)
            if !matches!(
                operation,
                RecoveryOperation::PlanSqlite | RecoveryOperation::PlanPostgres
            ) =>
        {
            protection.disclose_evidence(result)?
        }
        _ => result,
    };
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &result)?;
    writeln!(stdout)?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", diagnostic_redaction::recovery_code(error.as_ref()));
            ExitCode::FAILURE
        }
    }
}

//! Deployment-pinned trust for the protected manual journal endpoint.

use std::{fs::File, io::ErrorKind, num::NonZeroUsize, path::Path, sync::Arc};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;

use security_services::{
    context::builder::SecurityContext,
    enforcement::integration::storage::book_protection_exists,
    evaluation::EvaluationBudget,
    key_policy::{
        book_keys::BookKeys, lifecycle::generation_requirements::KeyLifetime,
        security_domains::KeyDomain, signing_keys::PublicationKey,
    },
    monetary_security::resources::JournalAmountLimits,
    policies::{
        registry::{SnapshotBudget, StoredAuthority},
        repositories::AuthorityRepository,
    },
    resource_security::{admission_control::read_complete, budgets::ByteBudget},
};
use store::{Graph, StoreError};

const TRUST_DIR: &str = "VIMBAI_JOURNAL_TRUST_DIRECTORY";
const TRUST_BYTES: &str = "VIMBAI_JOURNAL_TRUST_MAX_BYTES";
const DEFAULT_TRUST_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    book_id: String,
    organisation_id: Option<String>,
    revision: String,
    keys: Vec<KeyConfiguration>,
    authority_envelope_bytes: NonZeroUsize,
    authority_records: NonZeroUsize,
    evaluation_rules: NonZeroUsize,
    decimal_digits: NonZeroUsize,
    journal_amount_limits: Option<JournalAmountLimits>,
    ledger_read_page_limit: Option<NonZeroUsize>,
    ledger_read_line_limit: Option<NonZeroUsize>,
    ledger_report_record_limit: Option<NonZeroUsize>,
    ledger_report_byte_limit: Option<NonZeroUsize>,
    ledger_report_work_limit: Option<NonZeroUsize>,
    ledger_checkpoint: Option<LedgerCheckpointConfiguration>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LedgerCheckpointConfiguration {
    spki_der_base64: String,
    envelope: String,
    pin: security_services::verification::policy_verification::LedgerCheckpointPin,
    max_envelope_bytes: NonZeroUsize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyConfiguration {
    spki_der_base64: String,
    not_before: u64,
    publish_until: u64,
    verify_until: u64,
    revoked_at: Option<u64>,
}

#[derive(Clone)]
pub(crate) enum JournalMode {
    Legacy,
    Protected(Arc<JournalTrust>),
}

pub(crate) fn is_protected_journal_operation(request: &axum::extract::Request) -> bool {
    if *request.method() == axum::http::Method::POST && is_backup_restore(request.uri().path()) {
        return true;
    }
    let route = request
        .uri()
        .path()
        .strip_prefix("/records/accounting/")
        .or_else(|| request.uri().path().strip_prefix("/accounting/"));
    if request.method() == axum::http::Method::GET || request.method() == axum::http::Method::HEAD {
        return route.is_some_and(|path| {
            matches!(
                path,
                "accounts"
                    | "journal-entries"
                    | "general-ledger"
                    | "trial-balance"
                    | "income-statement"
                    | "balance-sheet"
                    | "cash-flow"
                    | "bank-reconciliation"
                    | "closed-periods"
                    | "ledger/integrity"
                    | "ledger/checkpoint-candidate"
                    | "ledger/recovery-readiness"
            ) || path
                .strip_prefix("bank-reconciliation/latest/")
                .is_some_and(|id| !id.is_empty() && !id.contains('/'))
                || path
                    .strip_prefix("ledgers/")
                    .is_some_and(|id| !id.is_empty() && !id.contains('/'))
                || path
                    .strip_prefix("accounts/")
                    .and_then(|tail| tail.split_once('/'))
                    .is_some_and(|(id, action)| {
                        !id.is_empty() && matches!(action, "period-activity" | "postings")
                    })
                || path.split_once('/').is_some_and(|(collection, id)| {
                    matches!(collection, "accounts" | "journal-entries")
                        && !id.is_empty()
                        && !id.contains('/')
                })
        });
    }
    if *request.method() != axum::http::Method::POST {
        return false;
    }
    route.is_some_and(|path| {
        matches!(
            path,
            "journal-entries"
                | "journal-reviews"
                | "offline-device-quarantines"
                | "closed-periods"
                | "closed-periods/reopen"
                | "bank-reconciliation"
                | "journal-delegation-challenges"
                | "delegated-journals"
        ) || path.starts_with("journal-reviews/")
            || path
                .strip_prefix("journal-entries/")
                .and_then(|tail| tail.split_once('/'))
                .is_some_and(|(entry, action)| !entry.is_empty() && action == "reverse")
    })
}

fn is_backup_restore(path: &str) -> bool {
    let path = path.strip_prefix("/records").unwrap_or(path);
    ["/backups/", "/backup/", "/encrypted-backup/backup/"]
        .into_iter()
        .any(|prefix| {
            path.strip_prefix(prefix)
                .and_then(|tail| tail.strip_suffix("/restore"))
                .is_some_and(|id| !id.is_empty() && !id.contains('/'))
        })
}

pub(crate) fn requested_book(headers: &axum::http::HeaderMap) -> Result<&str, StoreError> {
    let mut values = headers.get_all("x-book-id").iter();
    let book = values
        .next()
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|book| !book.is_empty() && !book.chars().any(char::is_control))
        .ok_or_else(|| StoreError::BadRequest("X-Book-Id is required".into()))?;
    if values.next().is_some() {
        return Err(StoreError::BadRequest(
            "supply exactly one X-Book-Id".into(),
        ));
    }
    Ok(book)
}

pub(crate) fn mode(graph: &(impl Graph + ?Sized), book: &str) -> Result<JournalMode, StoreError> {
    Ok(match resolve(graph, book)? {
        Some(trust) => JournalMode::Protected(Arc::new(trust)),
        None => JournalMode::Legacy,
    })
}

pub(crate) struct JournalTrust {
    keys: BookKeys,
    revision: String,
    snapshot_budget: SnapshotBudget,
    pub(crate) evaluation_budget: EvaluationBudget,
    pub(crate) journal_amount_limits: JournalAmountLimits,
    pub(crate) ledger_read_page_limit: NonZeroUsize,
    pub(crate) ledger_read_line_limit: NonZeroUsize,
    pub(crate) ledger_report_budget: store::protected_reporting::ReportBudget,
    pub(crate) ledger_report_work_limit: NonZeroUsize,
    pub(crate) ledger_checkpoint:
        Option<security_services::verification::policy_verification::RetainedLedgerCheckpoint>,
}

impl JournalTrust {
    pub(crate) fn require_separate_offline_key(&self, key: &[u8]) -> Result<(), StoreError> {
        self.keys.require_separate_offline_key(key)
    }

    pub(crate) fn load(
        &self,
        graph: &(impl Graph + ?Sized),
        context: &SecurityContext,
    ) -> Result<StoredAuthority, StoreError> {
        let repo = AuthorityRepository::for_trusted_keys(graph, &self.keys, self.snapshot_budget);
        repo.load_pinned(context, &self.revision)
    }
}

pub(crate) fn resolve(
    graph: &(impl Graph + ?Sized),
    book: &str,
) -> Result<Option<JournalTrust>, StoreError> {
    let configured = match std::env::var_os(TRUST_DIR) {
        Some(directory) if !directory.is_empty() => {
            let limit = match std::env::var(TRUST_BYTES) {
                Ok(value) => value.parse::<NonZeroUsize>().map_err(|_| unavailable())?,
                Err(std::env::VarError::NotPresent) => {
                    NonZeroUsize::new(DEFAULT_TRUST_BYTES).ok_or_else(unavailable)?
                }
                Err(std::env::VarError::NotUnicode(_)) => return Err(unavailable()),
            };
            read_config(Path::new(&directory), book, limit)?
        }
        Some(_) => return Err(unavailable()),
        None => None,
    };
    if configured.is_none() && book_protection_exists(graph, book)? {
        return Err(unavailable());
    }
    Ok(configured)
}

fn read_config(
    directory: &Path,
    book: &str,
    limit: NonZeroUsize,
) -> Result<Option<JournalTrust>, StoreError> {
    if !directory.metadata().map_err(|_| unavailable())?.is_dir() {
        return Err(unavailable());
    }
    let filename = format!(
        "{}.json",
        store::journal_security::security_authority_head_id(book)
    );
    let path = directory.join(filename);
    match path.metadata() {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(unavailable()),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(unavailable()),
    }
    let file = File::open(path).map_err(|_| unavailable())?;
    if !file.metadata().map_err(|_| unavailable())?.is_file() {
        return Err(unavailable());
    }
    let bytes = read_complete(file, ByteBudget::new(limit)).map_err(|_| unavailable())?;
    let config: Configuration = serde_json::from_slice(&bytes).map_err(|_| unavailable())?;
    if config.book_id != book {
        return Err(unavailable());
    }
    let keys = config
        .keys
        .into_iter()
        .map(|key| {
            let der = STANDARD
                .decode(key.spki_der_base64)
                .map_err(|_| unavailable())?;
            PublicationKey::from_spki(
                &der,
                KeyLifetime {
                    not_before: key.not_before,
                    publish_until: key.publish_until,
                    verify_until: key.verify_until,
                },
                key.revoked_at,
            )
            .map_err(|_| unavailable())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let domain =
        KeyDomain::new(config.book_id, config.organisation_id).map_err(|_| unavailable())?;
    let keys = BookKeys::from_trusted_configuration(domain, keys).map_err(|_| unavailable())?;
    let ledger_checkpoint = config.ledger_checkpoint.map(|checkpoint| {
        let der = STANDARD.decode(checkpoint.spki_der_base64).map_err(|_| unavailable())?;
        security_services::verification::policy_verification::RetainedLedgerCheckpoint::from_host_configuration(
            &keys, der, checkpoint.envelope, checkpoint.pin, checkpoint.max_envelope_bytes,
        ).map_err(|_| unavailable())
    }).transpose()?;
    let default_page = NonZeroUsize::new(crate::pagination::MAX_PAGE).ok_or_else(unavailable)?;
    let default_report_bytes = NonZeroUsize::new(DEFAULT_TRUST_BYTES).ok_or_else(unavailable)?;
    let default_report_work = default_page
        .checked_mul(default_page)
        .ok_or_else(unavailable)?;
    Ok(Some(JournalTrust {
        ledger_checkpoint,
        ledger_report_budget: store::protected_reporting::ReportBudget::new(
            config.ledger_report_record_limit.unwrap_or(default_page),
            config
                .ledger_report_byte_limit
                .unwrap_or(default_report_bytes),
        ),
        ledger_report_work_limit: config
            .ledger_report_work_limit
            .unwrap_or(default_report_work),
        ledger_read_page_limit: config.ledger_read_page_limit.unwrap_or(default_page),
        ledger_read_line_limit: config.ledger_read_line_limit.unwrap_or(default_page),
        keys,
        revision: config.revision,
        snapshot_budget: SnapshotBudget {
            envelope_bytes: config.authority_envelope_bytes,
            records: config.authority_records,
        },
        evaluation_budget: EvaluationBudget {
            rules: config.evaluation_rules,
            decimal_digits: config.decimal_digits,
        },
        journal_amount_limits: config.journal_amount_limits.unwrap_or(JournalAmountLimits {
            max_lines: limit,
            max_operand_bytes: limit,
            max_scan_work: limit,
        }),
    }))
}

pub(crate) fn unavailable() -> StoreError {
    StoreError::Graph("protected journal authority configuration is unavailable".into())
}

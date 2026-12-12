//! Local-runtime route for staging encrypted provisional journal commands.

use std::{
    collections::BTreeMap,
    fs::File,
    io::ErrorKind,
    num::{NonZeroU64, NonZeroUsize},
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::{
    extract::State,
    http::{header::CACHE_CONTROL, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use security_services::{
    context::builder::SecurityContext,
    enforcement::integration::application::next_offline_submission,
    enforcement::integration::local_runtime::{
        record_replica_confirmation, stage_replica_command, SignedOfflineCommand,
    },
    key_policy::{
        device_keys::OfflineVerificationKey, security_domains::KeyDomain,
        storage_keys::import_book_storage_key,
    },
    ledger_security::reconciliation_access,
    offline_security::{
        authority_model::OfflineAuthority,
        delegated_authority::ReplicaTrust,
        local_security_context::LocalSecurityContext,
        permissions::{restrictions::LeaseRestrictions, scope::JournalOperation},
        time::{clock_rollback::ClockAnchor, trusted_time_contract::TrustedTimeWindow},
    },
    policies::registry::StoredAuthority,
    resource_security::{admission_control::read_complete, budgets::ByteBudget},
    synchronisation_security::{
        peer_requirements::registered_peer, signature_requirements::require_separate_replica_keys,
    },
    transaction_security::receipts::{
        signature_requirements::OfflineReceiptSigner,
        verification::{verify_offline_receipt, ReplicaEnvelope},
    },
};
use serde::Deserialize;
use serde_json::{json, Value};
use store::{journal_security::security_authority_head_id, StoreError};

use crate::{
    journal_trust::{self, JournalMode},
    records::{answer, GraphHandle},
};

const DIRECTORY: &str = "VIMBAI_OFFLINE_STAGING_DIRECTORY";
const CONFIG_LIMIT: &str = "VIMBAI_OFFLINE_STAGING_CONFIG_BYTES";
const CONFIRMATION_DIRECTORY: &str = "VIMBAI_OFFLINE_CONFIRMATION_DIRECTORY";
const CONFIRMATION_LIMIT: &str = "VIMBAI_OFFLINE_CONFIRMATION_CONFIG_BYTES";

pub(crate) struct StagingHost {
    directory: PathBuf,
    config_bytes: NonZeroUsize,
}

impl StagingHost {
    pub(crate) fn from_environment(loopback: bool) -> Result<Option<Self>, StoreError> {
        Self::from_config_directory(DIRECTORY, CONFIG_LIMIT, loopback)
    }

    pub(crate) fn confirmation_from_environment(
        loopback: bool,
    ) -> Result<Option<Self>, StoreError> {
        Self::from_config_directory(CONFIRMATION_DIRECTORY, CONFIRMATION_LIMIT, loopback)
    }

    fn from_config_directory(
        directory_name: &str,
        limit_name: &str,
        loopback: bool,
    ) -> Result<Option<Self>, StoreError> {
        let Some(directory) = std::env::var_os(directory_name) else {
            return Ok(None);
        };
        let config_bytes = std::env::var(limit_name)
            .map_err(|_| unavailable())?
            .parse()
            .map_err(|_| unavailable())?;
        if !loopback || directory.is_empty() {
            return Err(unavailable());
        }
        let directory = PathBuf::from(directory);
        let metadata = directory.metadata().map_err(|_| unavailable())?;
        if !metadata.is_dir() || !controlled_permissions(&metadata, false) {
            return Err(unavailable());
        }
        Ok(Some(Self {
            directory,
            config_bytes,
        }))
    }

    fn book_configuration(&self, book: &str) -> Result<Configuration, StoreError> {
        let address = security_authority_head_id(book);
        let file = open_controlled(
            &self.directory.join(format!("{address}.replica.json")),
            false,
        )?;
        let bytes =
            read_complete(file, ByteBudget::new(self.config_bytes)).map_err(|_| unavailable())?;
        let configuration: Configuration =
            serde_json::from_slice(&bytes).map_err(|_| unavailable())?;
        if configuration.book_id != book {
            return Err(unavailable());
        }
        Ok(configuration)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    book_id: String,
    organisation_id: Option<String>,
    storage_key_id: String,
    issuer: VerificationConfiguration,
    receipt_verification: Option<VerificationConfiguration>,
    receipt_bytes: Option<NonZeroUsize>,
    devices: BTreeMap<String, DeviceConfiguration>,
    minimum_time: u64,
    clock_uncertainty_seconds: u64,
    maximum_lease_seconds: NonZeroU64,
    maximum_commands: NonZeroU64,
    lease_bytes: NonZeroUsize,
    submission_bytes: NonZeroUsize,
    command_bytes: NonZeroUsize,
    operations: Vec<JournalOperation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VerificationConfiguration {
    spki_der_base64: String,
    not_before: u64,
    verify_until: u64,
    revoked_at: Option<u64>,
}

impl VerificationConfiguration {
    fn import(self, domain: &KeyDomain) -> Result<OfflineVerificationKey, StoreError> {
        let der = STANDARD
            .decode(self.spki_der_base64)
            .map_err(|_| unavailable())?;
        OfflineVerificationKey::from_provider(
            domain.clone(),
            der,
            self.not_before,
            self.verify_until,
            self.revoked_at,
        )
        .map_err(|_| unavailable())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceConfiguration {
    actor_id: String,
    revocation_epoch: String,
    verification: VerificationConfiguration,
    #[serde(default)]
    retained_confirmations: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    device_id: String,
    lease: String,
    submission: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReceiptRequest {
    device_id: String,
    receipt: ReplicaEnvelope,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OutboxRequest {
    device_id: String,
    lease_digest: Option<String>,
}

pub(crate) fn router(graph: GraphHandle, host: StagingHost) -> Router {
    Router::new()
        .route("/accounting/offline-journal-submissions", post(stage))
        .route(
            "/records/accounting/offline-journal-submissions",
            post(stage),
        )
        .route("/accounting/offline-journal-outbox", post(outbox))
        .route("/records/accounting/offline-journal-outbox", post(outbox))
        .route("/accounting/offline-journal-receipts", post(apply_receipt))
        .route(
            "/records/accounting/offline-journal-receipts",
            post(apply_receipt),
        )
        .with_state((graph, Arc::new(host)))
}

pub(crate) fn confirmation_router(graph: GraphHandle, host: StagingHost) -> Router {
    Router::new()
        .route("/accounting/offline-journal-confirmations", post(confirm))
        .route(
            "/records/accounting/offline-journal-confirmations",
            post(confirm),
        )
        .with_state((graph, Arc::new(host)))
}

async fn confirm(
    State((graph, host)): State<(GraphHandle, Arc<StagingHost>)>,
    headers: HeaderMap,
    Json(request): Json<Request>,
) -> Response {
    let book = match journal_trust::requested_book(&headers) {
        Ok(book) => book,
        Err(error) => return answer(Err(error)),
    };
    let (identity, fences) =
        match crate::identity::verified_journal_authentication(&graph, &headers) {
            Ok(authenticated) => authenticated,
            Err(response) => return *response,
        };
    let context =
        match crate::journal_workflow::trusted_book_admission(&graph, book, identity, fences) {
            Ok(context) => context,
            Err(response) => return *response,
        };
    match confirm_for_context(&graph, &host, &context, request) {
        Ok((receipt, proof)) => (
            StatusCode::OK,
            Json(json!({
                "status": "confirmed", "receipt": receipt, "signed_receipt": proof,
            })),
        )
            .into_response(),
        Err(error) => answer(Err(error)),
    }
}

async fn stage(
    State((graph, host)): State<(GraphHandle, Arc<StagingHost>)>,
    headers: HeaderMap,
    Json(request): Json<Request>,
) -> Response {
    let book = match journal_trust::requested_book(&headers) {
        Ok(book) => book,
        Err(error) => return answer(Err(error)),
    };
    let (identity, fences) =
        match crate::identity::verified_local_journal_authentication(&graph, &headers) {
            Ok(authenticated) => authenticated,
            Err(response) => return *response,
        };
    let context =
        match crate::journal_workflow::trusted_book_admission(&graph, book, identity, fences) {
            Ok(context) => context,
            Err(response) => return *response,
        };
    match stage_for_context(&graph, &host, &context, request) {
        Ok(receipt) => (StatusCode::ACCEPTED, Json(json!({
            "status": "provisional", "id": receipt.id, "sequence": receipt.sequence, "replayed": receipt.replayed,
        }))).into_response(),
        Err(error) => answer(Err(error)),
    }
}

async fn outbox(
    State((graph, host)): State<(GraphHandle, Arc<StagingHost>)>,
    headers: HeaderMap,
    Json(request): Json<OutboxRequest>,
) -> Response {
    let book = match journal_trust::requested_book(&headers) {
        Ok(book) => book,
        Err(error) => return answer(Err(error)),
    };
    let (identity, fences) =
        match crate::identity::verified_local_journal_authentication(&graph, &headers) {
            Ok(authenticated) => authenticated,
            Err(response) => return *response,
        };
    let context =
        match crate::journal_workflow::trusted_book_admission(&graph, book, identity, fences) {
            Ok(context) => context,
            Err(response) => return *response,
        };
    let result = (|| {
        let prepared = prepare_intake(&graph, &host, &context, &request.device_id)?;
        let local = LocalSecurityContext::admit(
            &context,
            &prepared.domain,
            OfflineAuthority::SharedReplica,
            prepared.time,
        )?;
        let storage = prepared.storage_key(&host)?;
        let trust = prepared.trust(&request.device_id)?;
        next_offline_submission(
            graph.as_ref(),
            &local,
            &trust,
            &prepared.authority,
            &storage,
            prepared.time,
            &prepared.device_fence,
            request.lease_digest.as_deref(),
        )
    })();
    let mut response = match result {
        Ok(Some(submission)) => Json(submission).into_response(),
        Ok(None) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => answer(Err(error)),
    };
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn apply_receipt(
    State((graph, host)): State<(GraphHandle, Arc<StagingHost>)>,
    headers: HeaderMap,
    Json(request): Json<ReceiptRequest>,
) -> Response {
    let book = match journal_trust::requested_book(&headers) {
        Ok(book) => book,
        Err(error) => return answer(Err(error)),
    };
    let (identity, fences) =
        match crate::identity::verified_local_journal_authentication(&graph, &headers) {
            Ok(authenticated) => authenticated,
            Err(response) => return *response,
        };
    let context =
        match crate::journal_workflow::trusted_book_admission(&graph, book, identity, fences) {
            Ok(context) => context,
            Err(response) => return *response,
        };
    let result = (|| {
        let prepared = prepare_intake(&graph, &host, &context, &request.device_id)?;
        let key = prepared.require_receipt_key()?;
        let bytes = prepared.receipt_bytes.ok_or_else(unavailable)?;
        let local = LocalSecurityContext::admit(
            &context,
            &prepared.domain,
            OfflineAuthority::SharedReplica,
            prepared.time,
        )?;
        let verified = verify_offline_receipt(
            &serde_json::to_string(&request.receipt).map_err(|_| unavailable())?,
            key.require_current(&prepared.domain, prepared.time)?,
            &prepared.domain,
            &context,
            &request.device_id,
            prepared.time,
            bytes,
        )?;
        let storage = prepared.storage_key(&host)?;
        let applied = record_replica_confirmation(
            graph.as_ref(),
            &local,
            &prepared.authority,
            &prepared.domain,
            &storage,
            prepared.time,
            &prepared.device_fence,
            verified,
            key.expires_at(),
        )?;
        Ok(json!({"status": "confirmed", "id": applied.id, "replayed": applied.replayed}))
    })();
    answer(result)
}

struct PreparedIntake {
    authority: StoredAuthority,
    domain: KeyDomain,
    device_fence: store::journal_admission::JournalRecordFence,
    time: TrustedTimeWindow,
    issuer: OfflineVerificationKey,
    device: OfflineVerificationKey,
    receipt_key: Option<OfflineVerificationKey>,
    receipt_bytes: Option<NonZeroUsize>,
    epoch: String,
    restriction: LeaseRestrictions,
    storage_key_id: String,
    budget: security_services::evaluation::EvaluationBudget,
    amount_limits: security_services::monetary_security::resources::JournalAmountLimits,
    retained_confirmations: BTreeMap<String, String>,
}

impl PreparedIntake {
    fn require_receipt_key(&self) -> Result<&OfflineVerificationKey, StoreError> {
        self.receipt_key.as_ref().ok_or_else(unavailable)
    }

    fn storage_key(
        &self,
        host: &StagingHost,
    ) -> Result<
        security_services::data_protection::storage::encryption_requirements::BookStorageKey,
        StoreError,
    > {
        let address = security_authority_head_id(self.domain.book_id());
        let key_address = common::hash::sha256_hex(self.storage_key_id.as_bytes());
        let file = open_controlled(
            &host.directory.join(format!("{address}.{key_address}.key")),
            true,
        )?;
        import_book_storage_key(self.domain.clone(), self.storage_key_id.clone(), file)
            .map_err(|_| unavailable())
    }

    fn trust<'a>(&'a self, device_id: &'a str) -> Result<ReplicaTrust<'a>, StoreError> {
        Ok(ReplicaTrust {
            domain: &self.domain,
            device_id,
            issuer_public_key: self.issuer.require_current(&self.domain, self.time)?,
            device_public_key: self.device.require_current(&self.domain, self.time)?,
            expected_revocation_epoch: &self.epoch,
            key_expiry: Some(self.issuer.expires_at().min(self.device.expires_at())),
            restrictions: &self.restriction,
        })
    }
}

fn prepare_intake(
    graph: &GraphHandle,
    host: &StagingHost,
    context: &SecurityContext,
    device_id: &str,
) -> Result<PreparedIntake, StoreError> {
    let scope = context.scope();
    let JournalMode::Protected(journal) = journal_trust::mode(graph.as_ref(), &scope.book_id)?
    else {
        return Err(StoreError::Forbidden(
            "offline submission requires a protected Book authority".into(),
        ));
    };
    let authority = journal.load(graph.as_ref(), context)?;
    let mut config = host.book_configuration(&scope.book_id)?;
    let device = config
        .devices
        .remove(device_id)
        .ok_or_else(device_refused)?;
    if device.actor_id != scope.user_id {
        return Err(device_refused());
    }
    let device_fence = registered_peer(graph.as_ref(), scope, device_id, book_sync::sync::DEVICE)?;

    let domain =
        KeyDomain::new(config.book_id, config.organisation_id).map_err(|_| unavailable())?;
    domain.require_context(context)?;
    let earliest = common::clock::unix_seconds().ok_or_else(unavailable)?;
    let latest = earliest
        .checked_add(config.clock_uncertainty_seconds)
        .ok_or_else(unavailable)?;
    let time = TrustedTimeWindow::from_provider(
        earliest,
        latest,
        config.clock_uncertainty_seconds,
        ClockAnchor::from_retained_bound(config.minimum_time),
    )?;
    let issuer = config.issuer.import(&domain)?;
    let device_key = device.verification.import(&domain)?;
    journal.require_separate_offline_key(issuer.public_spki())?;
    journal.require_separate_offline_key(device_key.public_spki())?;
    let receipt_key = config
        .receipt_verification
        .map(|key| key.import(&domain))
        .transpose()?;
    require_separate_replica_keys(&issuer, &device_key, receipt_key.as_ref())?;
    if let Some(receipt) = &receipt_key {
        journal.require_separate_offline_key(receipt.public_spki())?;
    }

    let restriction = LeaseRestrictions {
        maximum_duration: config.maximum_lease_seconds,
        maximum_commands: config.maximum_commands,
        lease_bytes: config.lease_bytes,
        submission_bytes: config.submission_bytes,
        command_bytes: config.command_bytes,
        allowed_operations: config.operations.into_iter().collect(),
    };
    Ok(PreparedIntake {
        authority,
        domain,
        device_fence,
        time,
        issuer,
        device: device_key,
        epoch: device.revocation_epoch,
        receipt_key,
        receipt_bytes: config.receipt_bytes,
        restriction,
        storage_key_id: config.storage_key_id,
        budget: journal.evaluation_budget,
        amount_limits: journal.journal_amount_limits,
        retained_confirmations: device.retained_confirmations,
    })
}

fn stage_for_context(
    graph: &GraphHandle,
    host: &StagingHost,
    context: &SecurityContext,
    request: Request,
) -> Result<store::offline_journal::OfflineStageReceipt, StoreError> {
    let prepared = prepare_intake(graph, host, context, &request.device_id)?;
    let local = LocalSecurityContext::admit(
        context,
        &prepared.domain,
        OfflineAuthority::SharedReplica,
        prepared.time,
    )?;
    let storage = prepared.storage_key(host)?;
    let trust = prepared.trust(&request.device_id)?;
    stage_replica_command(
        graph.as_ref(),
        &local,
        &trust,
        &prepared.authority,
        &storage,
        prepared.time,
        SignedOfflineCommand {
            lease_envelope: &request.lease,
            submission_envelope: &request.submission,
            device_fence: &prepared.device_fence,
        },
        (prepared.budget.decimal_digits, prepared.amount_limits),
    )
}

fn confirm_for_context(
    graph: &GraphHandle,
    host: &StagingHost,
    context: &SecurityContext,
    request: Request,
) -> Result<
    (
        security_services::transaction_security::receipts::model::ConfirmedOfflineJournal,
        Value,
    ),
    StoreError,
> {
    let prepared = prepare_intake(graph, host, context, &request.device_id)?;
    let trust = prepared.trust(&request.device_id)?;
    let receipt_key = prepared.require_receipt_key()?;
    let address = security_authority_head_id(prepared.domain.book_id());
    let private_key = open_controlled(
        &host
            .directory
            .join(format!("{address}.{}.receipt.pk8", receipt_key.id())),
        true,
    )?;
    let signer = OfflineReceiptSigner::from_provider(
        private_key,
        receipt_key.require_current(&prepared.domain, prepared.time)?,
    )?;
    let receipt = reconciliation_access::confirm_with_retained(
        graph.as_ref(),
        context,
        &trust,
        &prepared.authority,
        prepared.time,
        SignedOfflineCommand {
            lease_envelope: &request.lease,
            submission_envelope: &request.submission,
            device_fence: &prepared.device_fence,
        },
        |lease| {
            let Some(raw) = prepared.retained_confirmations.get(lease) else {
                return Ok(None);
            };
            let limit = prepared.receipt_bytes.ok_or_else(unavailable)?;
            verify_offline_receipt(
                raw,
                receipt_key.require_current(&prepared.domain, prepared.time)?,
                &prepared.domain,
                context,
                &request.device_id,
                prepared.time,
                limit,
            )
            .map(Some)
        },
        |payload, key, confirmation, expires_at| {
            crate::accounting_book::with_journal_request(
                context,
                payload,
                prepared.budget,
                Some(prepared.amount_limits),
                "post",
                |posting, request, approval| {
                    if approval.is_some() {
                        return Err(StoreError::Forbidden(
                            "offline confirmation does not accept a journal approval envelope"
                                .into(),
                        ));
                    }
                    let guard =
                        security_services::ledger_security::contract::authorise_manual_journal(
                            context,
                            request,
                            &prepared.authority,
                            prepared.budget,
                            key,
                        )?
                        .before_unix_seconds(expires_at.min(receipt_key.expires_at()))?
                        .with_offline_confirmation(context.scope(), confirmation)?;
                    let committed = accounting::ledger_book::create_protected_entry(
                        graph.as_ref(),
                        context.scope(),
                        posting,
                        &guard,
                    )?;
                    reconciliation_access::verify_committed_effect(
                        graph.as_ref(),
                        context.scope(),
                        &guard,
                        &committed,
                    )?;
                    Ok(committed)
                },
            )
        },
    )?;
    if common::clock::unix_seconds().is_none_or(|time| time >= receipt_key.expires_at()) {
        return Err(unavailable());
    }
    let signed = signer.sign(&receipt)?;
    Ok((receipt, signed))
}

fn open_controlled(path: &Path, secret: bool) -> Result<File, StoreError> {
    let file = File::open(path).map_err(|error| match error.kind() {
        ErrorKind::NotFound => {
            StoreError::Forbidden("offline staging is not configured for this Book".into())
        }
        _ => unavailable(),
    })?;
    let metadata = file.metadata().map_err(|_| unavailable())?;
    if !metadata.is_file() || !controlled_permissions(&metadata, secret) {
        return Err(unavailable());
    }
    Ok(file)
}

#[cfg(unix)]
fn controlled_permissions(metadata: &std::fs::Metadata, secret: bool) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let forbidden = if secret { 0o077 } else { 0o022 };
    metadata.permissions().mode() & forbidden == 0
}

#[cfg(not(unix))]
fn controlled_permissions(_metadata: &std::fs::Metadata, _secret: bool) -> bool {
    // File ACL enforcement requires a reviewed platform-specific key provider.
    false
}

fn unavailable() -> StoreError {
    StoreError::Graph("local offline staging configuration is unavailable".into())
}

fn device_refused() -> StoreError {
    StoreError::Forbidden("verified offline replica device is not admitted".into())
}

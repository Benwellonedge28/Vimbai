//! Release one encrypted outbox item to the authenticated local sync client.

use serde::Serialize;
use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
use vimbai_store::{
    journal_admission::JournalRecordFence,
    offline_journal::OfflineOutbox,
    read::{field, refused},
    Graph, StoreError,
};

use crate::{
    concurrency_security::{contract::AdmissionRequirement, fencing},
    data_protection::storage::encryption_requirements::BookStorageKey,
    offline_security::{
        authority_model::OfflineAuthority, delegated_authority::ReplicaTrust,
        local_security_context::LocalSecurityContext,
        time::trusted_time_contract::TrustedTimeWindow,
        transactions::provisional_evidence::verify_signed_submission,
    },
    policies::{registry::StoredAuthority, versioning::epoch::validate_revision},
};

use super::local_runtime::open_provisional_record;

#[derive(Serialize)]
pub struct OutboxSubmission {
    id: String,
    sequence: u64,
    lease_digest: String,
    lease: String,
    submission: String,
}

#[allow(clippy::too_many_arguments)] // Keep device fence, key and time explicit at the offline boundary.
pub fn next_offline_submission(
    graph: &(impl Graph + ?Sized),
    local: &LocalSecurityContext<'_>,
    trust: &ReplicaTrust<'_>,
    authority: &StoredAuthority,
    storage: &BookStorageKey,
    time: TrustedTimeWindow,
    device: &JournalRecordFence,
    lease_digest: Option<&str>,
) -> Result<Option<OutboxSubmission>, StoreError> {
    local.require_authority(OfflineAuthority::SharedReplica)?;
    local.require_current(time)?;
    let context = local.context();
    trust.domain.require_context(context)?;
    authority.containment.require_integration(trust.device_id)?;
    authority.require_scope(context)?;
    trust.require_current_key(time)?;
    if let Some(lease) = lease_digest {
        validate_revision(lease)?;
    }
    let query = OfflineOutbox {
        device: trust.device_id,
        lease_digest,
        clock_lower_bound: time.earliest(),
        device_fence: device,
    };
    let bytes = query.command();
    let command = sha256_hex(&bytes);
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("offline outbox clock unavailable".into()))?;
    let scope = context.scope();
    let mut guard = fencing::guard(
        context,
        authority,
        &bytes,
        now,
        &command,
        AdmissionRequirement::RequireDurable,
    )?;
    if let Some(expiry) = trust.key_expiry {
        guard = guard.before_unix_seconds(expiry)?;
    }
    let Some(record) = graph.store_next_offline_submission(scope, query, &guard)? else {
        return Ok(None);
    };
    let plaintext =
        open_provisional_record(local, trust.domain, trust.device_id, storage, &record)?;
    let [lease, submission]: [String; 2] = serde_json::from_slice(&plaintext)
        .map_err(|_| refused("offline outbox evidence cannot be decoded"))?;
    let verified_lease = trust.verify_lease(local, &lease, time)?;
    let verified = verify_signed_submission(
        &submission,
        trust.device_public_key,
        &verified_lease,
        trust.restrictions,
        time,
    )?;
    authority
        .containment
        .require_command(verified.command().as_bytes())?;
    let anchor = verified.anchor();
    let id = vimbai_store::offline_journal::pending_id(
        scope,
        trust.device_id,
        anchor.lease_digest(),
        anchor.sequence(),
    );
    if id != field(&record, "id")
        || field(&record, "lease_digest") != anchor.lease_digest()
        || record["sequence"].as_u64() != Some(anchor.sequence())
        || field(&record, "submission_digest") != anchor.submission_digest()
        || verified_lease.policy_revision() != authority.revision_digest()
    {
        return Err(StoreError::Conflict(
            "offline outbox record does not match its signed submission".into(),
        ));
    }
    Ok(Some(OutboxSubmission {
        id,
        sequence: anchor.sequence(),
        lease_digest: anchor.lease_digest().to_owned(),
        lease,
        submission,
    }))
}

/// Save a protected reconciliation through the accounting calculator inside the native transaction.
/// The calculator is pure and must not call the store from within the transaction.
#[allow(clippy::too_many_arguments)] // Explicitly binds the accounting calculation, scope, replay key and resource budgets.
pub fn save_bank_reconciliation(
    graph: &(impl Graph + ?Sized),
    context: &crate::context::builder::SecurityContext,
    authority: &StoredAuthority,
    payload: &serde_json::Value,
    idempotency_key: &str,
    snapshot_budget: vimbai_store::protected_reporting::ReportBudget,
    evaluation: crate::evaluation::EvaluationBudget,
    work_limit: std::num::NonZeroUsize,
    calculate: impl FnOnce(
            &[serde_json::Value],
            &[serde_json::Value],
            &serde_json::Value,
        ) -> Result<serde_json::Value, StoreError>
        + Send,
) -> Result<serde_json::Value, StoreError> {
    use crate::{
        book_security::{access_requirements, policy_scope, reporting_disclosure},
        context::action::Action,
        evaluation::ProtectedRequest,
        ledger_security::reconciliation_access,
        resource_security::memory_requirements::require_json_bytes,
    };
    use std::collections::BTreeSet;
    use vimbai_store::{
        protected_reconciliation::{canonical, ReconciliationWrite, CREATE_RECONCILIATION},
        protected_reporting::ReportRead,
    };

    require_json_bytes(payload, snapshot_budget.byte_limit())?;
    let command =
        reconciliation_access::reconciliation_command(payload, evaluation.decimal_digits)?;
    let fields = command
        .as_object()
        .ok_or_else(|| refused("invalid reconciliation command"))?;
    let action =
        Action::new(CREATE_RECONCILIATION.into()).map_err(|error| refused(error.code()))?;
    let resource = policy_scope::report_resource(context, CREATE_RECONCILIATION, &command)?;
    let canonical = canonical(&command);
    let decimals = BTreeSet::from(["statement_balance".to_owned()]);
    let request = ProtectedRequest::from_executor(
        "report", &resource, &action, &canonical, fields, &decimals,
    )
    .map_err(|error| refused(error.code()))?;
    let guard = access_requirements::authorise_with_key(
        context,
        authority,
        &request,
        evaluation,
        idempotency_key,
    )?;
    let snapshot = ReportRead {
        operation: CREATE_RECONCILIATION,
        parameters: &command,
        budget: snapshot_budget,
    };
    let scope = context.scope();
    let mut calculate = Some(calculate);
    let result = graph.store_save_protected_reconciliation(
        scope,
        ReconciliationWrite {
            snapshot,
            security: &guard,
        },
        &mut |rows| {
            let inputs = reporting_disclosure::prepare_reconciliation_inputs(
                scope,
                rows,
                work_limit,
                evaluation.decimal_digits,
            )?;
            let calculate = calculate.take().ok_or_else(|| {
                StoreError::Conflict("reconciliation was already calculated".into())
            })?;
            let result = calculate(inputs.accounts(), inputs.journals(), &command)?;
            require_json_bytes(&result, snapshot_budget.byte_limit())?;
            reconciliation_access::require_disclosable_effect(
                &result,
                &command,
                evaluation.decimal_digits,
            )?;
            Ok(result)
        },
    )?;
    reconciliation_access::disclose_saved_effect(result, &command, evaluation.decimal_digits)
}

//! Persist a verified replica submission through the native provisional staging transaction.

use std::num::NonZeroUsize;

use p256::elliptic_curve::zeroize::Zeroizing;
use serde_json::json;
use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
use vimbai_store::{
    journal_admission::JournalRecordFence,
    offline_journal::{head_id, pending_id, OfflineStage, OfflineStageReceipt},
    read::{field, refused},
    replica_receipt::{AppliedReceipt, ReceiptApplication},
    Graph, Records, StoreError, OFFLINE_JOURNAL_HEAD, OFFLINE_JOURNAL_PENDING,
};

use crate::{
    concurrency_security::{contract::AdmissionRequirement, fencing},
    data_protection::storage::{
        context_binding::StorageBinding, encryption_requirements::BookStorageKey,
        rollback_requirements,
    },
    monetary_security::{resources::JournalAmountLimits, validation::check_manual_journal},
    offline_security::{
        authority_model::OfflineAuthority,
        delegated_authority::ReplicaTrust,
        local_security_context::LocalSecurityContext,
        permissions::scope::JournalOperation,
        time::trusted_time_contract::TrustedTimeWindow,
        transactions::{
            provisional_evidence::verify_provisional, sequence_requirements::SequenceAnchor,
        },
    },
    policies::registry::StoredAuthority,
    synchronisation_security::rollback_detection,
    transaction_security::{canonical_payload, receipts::verification::VerifiedOfflineReceipt},
};

pub struct SignedOfflineCommand<'a> {
    pub lease_envelope: &'a str,
    pub submission_envelope: &'a str,
    pub device_fence: &'a JournalRecordFence,
}

#[allow(clippy::too_many_arguments)] // Keep the replica authority, encryption and trusted clock inputs explicit.
pub fn stage_replica_command(
    graph: &(impl Graph + ?Sized),
    local: &LocalSecurityContext<'_>,
    trust: &ReplicaTrust<'_>,
    authority: &StoredAuthority,
    encryption: &BookStorageKey,
    time: TrustedTimeWindow,
    envelopes: SignedOfflineCommand<'_>,
    monetary_limits: (NonZeroUsize, JournalAmountLimits),
) -> Result<OfflineStageReceipt, StoreError> {
    let context = local.context();
    let scope = context.scope();
    authority.require_scope(context)?;
    authority.containment.require_integration(trust.device_id)?;
    let lease = trust.verify_lease(local, envelopes.lease_envelope, time)?;
    if authority.revision_digest() != lease.policy_revision() {
        return Err(StoreError::Forbidden(
            "offline lease does not match the Book authority revision".into(),
        ));
    }

    let head = head_id(scope, trust.device_id, lease.digest());
    let retained = match Records::new(graph, OFFLINE_JOURNAL_HEAD).get(scope, &head) {
        Ok(row) => Some(rollback_detection::read_anchor(
            &row,
            &head,
            scope,
            trust.device_id,
            lease.digest(),
        )?),
        Err(StoreError::NotFound) => None,
        Err(error) => return Err(error),
    };
    let (verified, _) = verify_provisional(
        envelopes.submission_envelope,
        trust.device_public_key,
        &lease,
        trust.restrictions,
        time,
        retained.as_ref(),
    )?;
    authority
        .containment
        .require_command(verified.command().as_bytes())?;
    if verified.operation() == JournalOperation::Post {
        let payload = canonical_payload::decode_object(verified.command().as_bytes())?;
        check_manual_journal(&payload, monetary_limits.0, Some(monetary_limits.1))?;
    }
    let submitted = verified.anchor();
    let binding = StorageBinding {
        domain: trust.domain,
        actor: &scope.user_id,
        device: trust.device_id,
        stream_digest: lease.digest(),
        sequence: submitted.sequence(),
        submission_digest: submitted.submission_digest(),
    };
    let plaintext = Zeroizing::new(
        serde_json::to_vec(&[envelopes.lease_envelope, envelopes.submission_envelope])
            .map_err(|_| refused("offline submission could not be encoded"))?,
    );
    let sealed = encryption.seal_offline_record(&binding, &plaintext)?;

    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("offline staging clock unavailable".into()))?;
    let operation_key = json!([
        "offline-journal-staging",
        lease.digest(),
        submitted.sequence()
    ])
    .to_string();
    let mut guard = fencing::guard(
        context,
        authority,
        submitted.submission_digest().as_bytes(),
        now,
        &operation_key,
        AdmissionRequirement::RequireDurable,
    )?
    .before_unix_seconds(lease.expires_at())?;
    if let Some(key_expiry) = trust.key_expiry {
        guard = guard.before_unix_seconds(key_expiry)?;
    }
    graph.store_stage_offline_journal(
        scope,
        OfflineStage {
            lease: lease.digest(),
            device: trust.device_id,
            sequence: submitted.sequence(),
            submission: submitted.submission_digest(),
            expected_head: retained
                .as_ref()
                .map(|anchor| (anchor.sequence(), anchor.submission_digest())),
            clock_lower_bound: time.earliest(),
            device_fence: Some(envelopes.device_fence),
            sealed_record: &sealed,
        },
        &guard,
    )
}

/// Recover the original signed evidence from a live provisional record for
/// connected revalidation. The plaintext stays in a zeroising buffer.
pub fn open_staged_command(
    graph: &(impl Graph + ?Sized),
    local: &LocalSecurityContext<'_>,
    trust: &ReplicaTrust<'_>,
    encryption: &BookStorageKey,
    time: TrustedTimeWindow,
    delegated_record_id: &str,
) -> Result<Zeroizing<Vec<u8>>, StoreError> {
    local.require_authority(OfflineAuthority::SharedReplica)?;
    local.require_current(time)?;
    let context = local.context();
    trust.domain.require_context(context)?;
    let scope = context.scope();
    let record = Records::new(graph, OFFLINE_JOURNAL_PENDING).get(scope, delegated_record_id)?;
    open_provisional_record(local, trust.domain, trust.device_id, encryption, &record)
}

/// Authenticate exactly the ciphertext selected by the fenced outbox read.
pub(crate) fn open_provisional_record(
    local: &LocalSecurityContext<'_>,
    domain: &crate::key_policy::security_domains::KeyDomain,
    device: &str,
    encryption: &BookStorageKey,
    record: &serde_json::Value,
) -> Result<Zeroizing<Vec<u8>>, StoreError> {
    let scope = local.context().scope();
    rollback_requirements::require_live_checkpoint(record)?;
    if field(record, "book_id") != scope.book_id
        || field(record, "user_id") != scope.user_id
        || field(record, "device_id") != device
        || field(record, "status") != "provisional"
    {
        return Err(StoreError::NotFound);
    }
    let anchor = SequenceAnchor::from_retained_state(
        field(record, "lease_digest").to_owned(),
        record["sequence"]
            .as_u64()
            .ok_or_else(|| refused("invalid offline sequence"))?,
        field(record, "submission_digest").to_owned(),
    )?;
    let sealed = field(record, "sealed");
    if field(record, "sealed_digest") != sha256_hex(sealed.as_bytes()) {
        return Err(StoreError::Conflict(
            "provisional storage evidence failed verification".into(),
        ));
    }
    let binding = StorageBinding {
        domain,
        actor: &scope.user_id,
        device,
        stream_digest: anchor.lease_digest(),
        sequence: anchor.sequence(),
        submission_digest: anchor.submission_digest(),
    };
    encryption.open_offline_record(&binding, sealed)
}

#[allow(clippy::too_many_arguments)] // Keep the receipt, device fence and verification deadline explicit.
pub fn record_replica_confirmation(
    graph: &(impl Graph + ?Sized),
    local: &LocalSecurityContext<'_>,
    authority: &StoredAuthority,
    domain: &crate::key_policy::security_domains::KeyDomain,
    encryption: &BookStorageKey,
    time: TrustedTimeWindow,
    device: &JournalRecordFence,
    verified: VerifiedOfflineReceipt,
    verification_deadline: u64,
) -> Result<AppliedReceipt, StoreError> {
    local.require_authority(OfflineAuthority::SharedReplica)?;
    local.require_current(time)?;
    let context = local.context();
    domain.require_context(context)?;
    authority.require_scope(context)?;
    let scope = context.scope();
    let document = &verified.document;
    authority
        .containment
        .require_integration(&document.device_id)?;
    let pending = pending_id(
        scope,
        &document.device_id,
        &document.lease_digest,
        document.sequence,
    );
    let staged = Records::new(graph, OFFLINE_JOURNAL_PENDING).get(scope, &pending)?;
    rollback_requirements::require_live_checkpoint(&staged)?;
    let binding = StorageBinding {
        domain,
        actor: context.actor().id(),
        device: &document.device_id,
        stream_digest: &document.lease_digest,
        sequence: document.sequence,
        submission_digest: &document.submission_digest,
    };
    encryption.open_offline_record(&binding, field(&staged, "sealed"))?;
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("offline receipt clock unavailable".into()))?;
    let guard = fencing::guard(
        context,
        authority,
        verified.payload_digest.as_bytes(),
        now,
        &document.id,
        AdmissionRequirement::RequireDurable,
    )?
    .before_unix_seconds(verification_deadline)?;
    graph.store_apply_offline_receipt(
        scope,
        ReceiptApplication {
            pending_id: &pending,
            lease_digest: &document.lease_digest,
            sequence: document.sequence,
            submission_digest: &document.submission_digest,
            authority_receipt_id: &document.id,
            journal_id: &document.journal_id,
            journal_hash: &document.journal_hash,
            sealed_digest: field(&staged, "sealed_digest"),
            payload_digest: &verified.payload_digest,
            clock_lower_bound: time.earliest(),
            signed_receipt: &verified.envelope,
            device,
        },
        &guard,
    )
}

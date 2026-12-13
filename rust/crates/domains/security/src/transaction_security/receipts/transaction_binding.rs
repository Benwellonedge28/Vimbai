//! Read and validate the durable confirmation returned by the authoritative journal.

use serde_json::Value;
use vimbai_store::{
    offline_confirmation::receipt_id, read::field, BookScope, Graph, Records, StoreError,
    JOURNAL_SECURITY_EVIDENCE, OFFLINE_CONFIRMATION,
};

use super::model::{ConfirmedOfflineJournal, ReceiptDocument};
use crate::cryptographic_policy::domain_separation::DocumentPurpose;
use crate::offline_security::{
    permissions::lease::VerifiedLease, transactions::sequence_requirements::SequenceAnchor,
};

pub(crate) fn committed_receipt(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    lease: &VerifiedLease,
    anchor: &SequenceAnchor,
    journal: &Value,
) -> Result<ConfirmedOfflineJournal, StoreError> {
    let id = receipt_id(scope, lease.device_id(), lease.digest(), anchor.sequence());
    let record = Records::new(graph, OFFLINE_CONFIRMATION).get(scope, &id)?;
    let journal_id = field(journal, "id");
    let journal_hash = field(journal, "entry_hash");
    if journal_id.is_empty()
        || journal_hash.is_empty()
        || record.get("restored").is_some()
        || field(&record, "id") != id
        || field(&record, "book_id") != scope.book_id
        || field(&record, "user_id") != scope.user_id
        || field(&record, "journal_id") != journal_id
        || field(&record, "journal_hash") != journal_hash
        || field(&record, "device_id") != lease.device_id()
        || field(&record, "lease_digest") != lease.digest()
        || record["sequence"].as_u64() != Some(anchor.sequence())
        || field(&record, "submission_digest") != anchor.submission_digest()
    {
        return Err(StoreError::Conflict(
            "offline confirmation does not match the committed journal".into(),
        ));
    }
    let invalid = || StoreError::Conflict("offline confirmation timestamp is invalid".into());
    let evidence = Records::new(graph, JOURNAL_SECURITY_EVIDENCE)
        .get(scope, field(&record, "journal_security_evidence_id"))?;
    if field(&evidence, "offline_confirmation_id") != id
        || field(&evidence, "journal_id") != journal_id
        || field(&evidence, "journal_hash") != journal_hash
        || field(&evidence, "book_id") != scope.book_id
        || field(&evidence, "user_id") != scope.user_id
    {
        return Err(invalid());
    }
    let committed_at_micros = evidence["recorded_at_micros"]
        .as_i64()
        .filter(|time| *time > 0)
        .ok_or_else(invalid)?;
    if record
        .get("committed_at_micros")
        .is_some_and(|time| time.as_i64() != Some(committed_at_micros))
    {
        return Err(invalid());
    }
    let signed_scope = ReceiptDocument {
        kind: DocumentPurpose::OfflineJournalReceipt.kind().to_owned(),
        id: id.clone(),
        book_id: scope.book_id.clone(),
        organisation_id: lease.organisation_id().map(str::to_owned),
        actor_id: scope.user_id.clone(),
        device_id: lease.device_id().to_owned(),
        lease_digest: lease.digest().to_owned(),
        sequence: anchor.sequence(),
        submission_digest: anchor.submission_digest().to_owned(),
        journal_id: journal_id.to_owned(),
        journal_hash: journal_hash.to_owned(),
        committed_at_micros,
    };
    Ok(ConfirmedOfflineJournal {
        id,
        sequence: anchor.sequence(),
        submission_digest: anchor.submission_digest().to_owned(),
        journal_id: journal_id.to_owned(),
        journal_hash: journal_hash.to_owned(),
        signed_scope,
    })
}

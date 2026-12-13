//! Commit an accounting reconciliation and the evidence of its authenticated origin together.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

use crate::{
    journal_security::{evidence_changed, JournalSecurityGuard},
    protected_reporting::ReportRead,
    read::field,
    stamped, BookScope, RecordKind, StoreError,
};

pub const CREATE_RECONCILIATION: &str = "bank-reconciliation-create";
pub fn canonical(parameters: &Value) -> Vec<u8> {
    json!(["vimbai.protected-reconciliation.v1", parameters])
        .to_string()
        .into_bytes()
}

pub type CalculateReconciliation<'a> =
    dyn FnMut(Vec<(String, Value)>) -> Result<Value, StoreError> + Send + 'a;

pub struct ReconciliationWrite<'a> {
    pub snapshot: ReportRead<'a>,
    pub security: &'a JournalSecurityGuard,
}

impl ReconciliationWrite<'_> {
    pub(crate) fn require_command(&self, scope: &BookScope) -> Result<(), StoreError> {
        if self.snapshot.operation != CREATE_RECONCILIATION {
            return Err(evidence_changed());
        }
        self.security
            .require_disclosure(scope, &canonical(self.snapshot.parameters))
    }

    fn record_id(&self) -> String {
        sha256_hex(
            format!(
                "vimbai.reconciliation-record.v1.{}",
                self.security.evidence_id()
            )
            .as_bytes(),
        )
    }

    fn require_binding(&self, record: &Value) -> Result<(), StoreError> {
        let command = self.snapshot.parameters;
        if field(record, "bank_account_number") != field(command, "bank_account")
            || field(record, "statement_date") != field(command, "statement_date")
            || field(record, "statement_balance") != field(command, "statement_balance")
        {
            return Err(evidence_changed());
        }
        Ok(())
    }

    fn result_hash(&self, record: &Value) -> Result<String, StoreError> {
        let mut canonical = record.clone();
        canonical.sort_all_objects();
        let bytes = serde_json::to_vec(&canonical).map_err(|_| evidence_changed())?;
        if bytes.len() > self.snapshot.budget.byte_limit().get() {
            return Err(StoreError::Conflict(
                "protected reconciliation exceeds its byte budget".into(),
            ));
        }
        Ok(sha256_hex(&bytes))
    }

    pub(crate) fn records(
        &self,
        scope: &BookScope,
        mut record: Value,
    ) -> Result<(Value, Value), StoreError> {
        self.require_binding(&record)?;
        let fields = record.as_object_mut().ok_or_else(evidence_changed)?;
        fields.insert("id".into(), json!(self.record_id()));
        fields.insert("book_id".into(), json!(scope.book_id));
        fields.insert("user_id".into(), json!(scope.user_id));
        stamped(fields);
        let mut evidence = self.security.operation_evidence()?;
        evidence["result_sha256"] = json!(self.result_hash(&record)?);
        evidence["reconciliation_id"] = json!(self.record_id());
        Ok((record, evidence))
    }

    pub(crate) fn replay(
        &self,
        scope: &BookScope,
        evidence: &Value,
        record: Value,
    ) -> Result<Value, StoreError> {
        self.security.require_operation_replay(scope, evidence)?;
        let id = self.record_id();
        if evidence.get("restored").is_some()
            || field(evidence, "reconciliation_id") != id
            || field(&record, "id") != id
            || field(&record, "book_id") != scope.book_id
            || field(&record, "user_id") != scope.user_id
            || field(evidence, "result_sha256") != self.result_hash(&record)?
        {
            return Err(evidence_changed());
        }
        self.require_binding(&record)?;
        self.security.checked_now()?;
        Ok(record)
    }
}

pub(crate) fn reject_evidence_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if kind == crate::RECONCILIATION_SECURITY_EVIDENCE {
        return Err(StoreError::Forbidden(
            "reconciliation security evidence is append-only".into(),
        ));
    }
    Ok(())
}

pub(crate) fn reject_family_write(kind: RecordKind) -> Result<(), StoreError> {
    if kind == crate::BANK_RECONCILIATION {
        return Err(StoreError::Forbidden(
            "reconciliation requires its dedicated write path".into(),
        ));
    }
    reject_evidence_mutation(kind)
}

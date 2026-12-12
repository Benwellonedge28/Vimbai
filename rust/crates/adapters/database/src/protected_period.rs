//! Persist protected period transitions with immutable evidence and durable replay.

use serde_json::{json, Value};
use vimbai_common::{dates::month_of, hash::sha256_hex};

use crate::{
    journal_security::{evidence_changed, JournalSecurityGuard},
    read::{field, refused},
    stamped, BookScope, StoreError,
};

#[derive(Clone, Copy)]
pub enum PeriodOperation {
    Close,
    Reopen,
}

impl PeriodOperation {
    pub fn action(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Reopen => "reopen",
        }
    }

    pub fn canonical(self, fields: &Value) -> Result<Vec<u8>, StoreError> {
        serde_json::to_vec(&json!([
            "vimbai.protected-period.v1",
            self.action(),
            fields
        ]))
        .map_err(|_| refused("period command cannot be encoded"))
    }
}

pub struct PeriodChange<'a> {
    pub operation: PeriodOperation,
    pub fields: &'a Value,
    pub security: &'a JournalSecurityGuard,
}

pub(crate) struct PeriodWrite {
    pub record: Value,
    pub evidence: Value,
    pub create: bool,
}

impl PeriodChange<'_> {
    pub(crate) fn require_command(&self, scope: &BookScope) -> Result<(), StoreError> {
        self.security
            .require_command(scope, &self.operation.canonical(self.fields)?)
    }

    pub(crate) fn month(&self) -> &str {
        field(self.fields, "period")
    }

    pub(crate) fn replay(&self, scope: &BookScope, stored: &Value) -> Result<Value, StoreError> {
        self.security.require_operation_replay(scope, stored)?;
        let snapshot = field(stored, "result");
        if field(stored, "result_sha256") != sha256_hex(snapshot.as_bytes())
            || field(stored, "operation") != self.operation.action()
        {
            return Err(evidence_changed());
        }
        let record = serde_json::from_str(snapshot).map_err(|_| evidence_changed())?;
        if field(&record, "id").is_empty()
            || field(&record, "book_id") != scope.book_id
            || field(&record, "period") != self.month()
        {
            return Err(evidence_changed());
        }
        self.security.checked_now()?;
        Ok(record)
    }

    pub(crate) fn write(
        &self,
        scope: &BookScope,
        active: Option<Value>,
    ) -> Result<PeriodWrite, StoreError> {
        let month = self.month();
        if month.len() != 7 || month_of(&format!("{month}-01")).as_deref() != Some(month) {
            return Err(refused("invalid period command"));
        }
        let (mut record, create) = match self.operation {
            PeriodOperation::Close => {
                if active.is_some() {
                    return Err(crate::journal_period_closed(month));
                }
                let date = field(self.fields, "closes_on");
                if month_of(date)
                    .filter(|day_month| day_month.as_str() >= month)
                    .is_none()
                {
                    return Err(refused("invalid period closing date"));
                }
                (
                    json!({
                        "id": sha256_hex(format!("vimbai.period-record.v1.{}", self.security.evidence_id()).as_bytes()),
                        "book_id": scope.book_id,
                        "user_id": scope.user_id, "period": month, "closes_on": date,
                        "closed_by": scope.user_id, "note": field(self.fields, "note"),
                    }),
                    true,
                )
            }
            PeriodOperation::Reopen => {
                let date = field(self.fields, "reopened_on");
                let reason = field(self.fields, "reopen_reason");
                if month_of(date).is_none() || reason.trim().is_empty() {
                    return Err(refused("invalid period reopening date or reason"));
                }
                let mut record =
                    active.ok_or_else(|| StoreError::Conflict("period is already open".into()))?;
                if date < field(&record, "closes_on") {
                    return Err(refused("period cannot reopen before its closing date"));
                }
                record["reopened_on"] = json!(date);
                record["reopened_by"] = json!(scope.user_id);
                record["reopen_reason"] = json!(reason);
                (record, false)
            }
        };
        if create {
            stamped(record.as_object_mut().ok_or_else(evidence_changed)?);
        }
        let snapshot = serde_json::to_string(&record).map_err(|_| evidence_changed())?;
        let mut evidence = self.security.operation_evidence()?;
        evidence["operation"] = json!(self.operation.action());
        evidence["result_sha256"] = json!(sha256_hex(snapshot.as_bytes()));
        evidence["result"] = json!(snapshot);
        Ok(PeriodWrite {
            record,
            evidence,
            create,
        })
    }
}

pub(crate) fn reject_evidence_mutation(kind: crate::RecordKind) -> Result<(), StoreError> {
    if kind == crate::PERIOD_SECURITY_EVIDENCE {
        return Err(StoreError::Forbidden(
            "period security evidence is append-only".into(),
        ));
    }
    Ok(())
}

pub(crate) fn reject_family_write(kind: crate::RecordKind) -> Result<(), StoreError> {
    if kind == crate::CLOSED_PERIOD {
        return Err(StoreError::Forbidden(
            "period records require the period write path".into(),
        ));
    }
    reject_evidence_mutation(kind)
}

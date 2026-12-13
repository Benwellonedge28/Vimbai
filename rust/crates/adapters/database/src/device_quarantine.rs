//! Commit terminal containment of a replica and its Book-scoped evidence atomically.

use serde_json::{json, Value};

use crate::{
    journal_security::{evidence_changed, JournalSecurityGuard},
    read::{field, refused},
    sync_device, BookScope, RecordKind, StoreError,
};

#[derive(Clone, Copy)]
pub enum DeviceQuarantineReason {
    Compromised,
    Lost,
    Recovered,
}

impl DeviceQuarantineReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::Compromised => "device_compromised",
            Self::Lost => "device_lost",
            Self::Recovered => "device_recovery_isolation",
        }
    }
}

pub struct DeviceQuarantine<'a> {
    pub device_id: &'a str,
    pub replacement_device_id: Option<&'a str>,
    pub reason: DeviceQuarantineReason,
    pub security: &'a JournalSecurityGuard,
}

pub fn canonical(
    device: &str,
    replacement: Option<&str>,
    reason: DeviceQuarantineReason,
) -> Vec<u8> {
    json!([
        "vimbai.sync-device-quarantine.v1",
        device,
        replacement,
        reason.code()
    ])
    .to_string()
    .into_bytes()
}

impl DeviceQuarantine<'_> {
    pub(crate) fn require_command(&self, scope: &BookScope) -> Result<(), StoreError> {
        if self.device_id.is_empty()
            || self
                .replacement_device_id
                .is_some_and(|id| id.is_empty() || id == self.device_id)
        {
            return Err(refused("invalid quarantine device selector"));
        }
        self.security.require_disclosure(
            scope,
            &canonical(self.device_id, self.replacement_device_id, self.reason),
        )
    }

    fn require_target(&self, scope: &BookScope, device: &Value) -> Result<(), StoreError> {
        if field(device, "id") != self.device_id
            || field(device, "device_id") != self.device_id
            || field(device, "book_id") != scope.book_id
            || field(device, "member_user_id").is_empty()
        {
            return Err(evidence_changed());
        }
        Ok(())
    }

    pub(crate) fn replay(
        &self,
        scope: &BookScope,
        evidence: &Value,
        device: &Value,
    ) -> Result<Value, StoreError> {
        self.security.require_operation_replay(scope, evidence)?;
        self.require_target(scope, device)?;
        if evidence.get("restored").is_some()
            || field(device, "quarantine_id") != self.security.evidence_id()
            || device["active"].as_bool() != Some(false)
            || field(evidence, "device_id") != self.device_id
            || field(evidence, "reason") != self.reason.code()
            || evidence["replacement_device_id"].as_str() != self.replacement_device_id
            || evidence["quarantined_at_micros"].as_i64().is_none()
            || evidence["quarantined_at_micros"] != device["quarantined_at_micros"]
        {
            return Err(evidence_changed());
        }
        self.security.checked_now()?;
        Ok(public_result(evidence))
    }

    pub(crate) fn write(
        &self,
        scope: &BookScope,
        mut device: Value,
        replacement: Option<Value>,
    ) -> Result<(Value, Value, Value), StoreError> {
        self.require_target(scope, &device)?;
        if !device["quarantine_id"].is_null() && device.get("restored").is_none() {
            return Err(StoreError::Conflict(
                "offline replica device is already quarantined".into(),
            ));
        }
        if let Some(expected) = self.replacement_device_id {
            let other = replacement.ok_or(StoreError::NotFound)?;
            sync_device::require_owner(
                &scope.book_id,
                field(&device, "member_user_id"),
                expected,
                &other,
            )?;
        }
        let now = self.security.checked_now()?;
        if let Some(fields) = device.as_object_mut() {
            fields.remove("restored");
        }
        device["active"] = json!(false);
        device["quarantine_id"] = json!(self.security.evidence_id());
        device["quarantined_at_micros"] = json!(now);
        let mut evidence = self.security.operation_evidence()?;
        evidence["device_id"] = json!(self.device_id);
        evidence["reason"] = json!(self.reason.code());
        evidence["replacement_device_id"] = json!(self.replacement_device_id);
        evidence["quarantined_at_micros"] = json!(now);
        let response = public_result(&evidence);
        Ok((device, evidence, response))
    }
}

fn public_result(evidence: &Value) -> Value {
    json!({
        "status": "quarantined", "id": evidence["id"], "device_id": evidence["device_id"],
        "reason": evidence["reason"], "replacement_device_id": evidence["replacement_device_id"],
        "quarantined_at_micros": evidence["quarantined_at_micros"],
    })
}

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if kind == crate::DEVICE_QUARANTINE_EVIDENCE {
        return Err(StoreError::Forbidden(
            "device quarantine evidence is append-only".into(),
        ));
    }
    Ok(())
}

pub(crate) fn require_restored(evidence: &Value) -> Result<(), StoreError> {
    if evidence["restored"].as_bool() != Some(true) {
        return reject_mutation(crate::DEVICE_QUARANTINE_EVIDENCE);
    }
    Ok(())
}

// The logical restore can add historical evidence to an isolated target, but
// it cannot replace a verified receipt or a different historical record.
pub(crate) fn require_restore_match(
    existing: Option<&Value>,
    candidate: &Value,
) -> Result<bool, StoreError> {
    match existing {
        None => Ok(true),
        Some(existing) if existing == candidate => Ok(false),
        Some(_) => Err(StoreError::Conflict(
            "device quarantine evidence already exists".into(),
        )),
    }
}

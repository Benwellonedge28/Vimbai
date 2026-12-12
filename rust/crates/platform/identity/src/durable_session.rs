//! Hosted access sessions stored independently of bearer credentials.

use serde_json::{json, Value};
use vimbai_store::{read::field, Graph, PlatformRecords, StoreError, AUTHENTICATED_SESSION};

pub fn generate_id() -> Result<String, StoreError> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes)
        .map_err(|_| StoreError::Graph("session randomness is unavailable".into()))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub struct DurableSessions<'a, G: Graph + ?Sized> {
    graph: &'a G,
    records: PlatformRecords<'a, G>,
}

impl<'a, G: Graph + ?Sized> DurableSessions<'a, G> {
    pub fn new(graph: &'a G) -> Self {
        Self {
            graph,
            records: PlatformRecords::new(graph, AUTHENTICATED_SESSION),
        }
    }

    pub fn create(&self, session: NewSession<'_>) -> Result<(), StoreError> {
        self.records.create(&session.record()?)?;
        Ok(())
    }

    pub fn create_with_totp(
        &self,
        session: NewSession<'_>,
        factor_binding: &str,
        step: u64,
        challenge_expires_at: i64,
    ) -> Result<(), StoreError> {
        let mut record = session.record()?;
        record["mfa_verified_at"] = json!(session.now);
        record["mfa_factor_binding"] = json!(factor_binding);
        self.graph
            .store_create_totp_session(vimbai_store::totp_session::TotpSessionWrite {
                account_id: session.actor,
                factor_binding,
                step,
                challenge_expires_at,
                session: &record,
            })
    }

    pub fn active(
        &self,
        id: &str,
        actor: &str,
        credential_epoch: Option<&str>,
        now: i64,
    ) -> Result<Option<Value>, StoreError> {
        Ok(self
            .records
            .get(id)?
            .filter(|record| valid(record, actor, credential_epoch, now)))
    }

    pub fn owner(&self, id: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .records
            .get(id)?
            .filter(|session| session["active"].as_bool() == Some(true))
            .map(|session| field(&session, "actor_id").to_owned())
            .filter(|owner| !owner.is_empty()))
    }

    pub fn revoke(&self, id: &str) -> Result<bool, StoreError> {
        Ok(self
            .records
            .update(id, &json!({"active": false}))?
            .is_some())
    }

    pub fn listed(
        &self,
        actor: &str,
        credential_epoch: Option<&str>,
        now: i64,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let records = self.records.matching("actor_id", actor, limit)?;
        Ok(records
            .into_iter()
            .filter(|record| valid(record, actor, credential_epoch, now))
            .map(|record| {
                json!({
                    "session_id": field(&record, "id"),
                    "user_id": actor,
                    "created_at": record["created_at"],
                    "last_activity": record["last_activity"],
                    "ip_address": record["ip_address"],
                })
            })
            .collect())
    }
}

pub struct NewSession<'a> {
    pub id: &'a str,
    pub actor: &'a str,
    pub now: i64,
    pub expires_at: i64,
    pub timestamp: &'a str,
    pub credential_epoch: Option<&'a str>,
    pub ip_address: Option<&'a str>,
}

impl NewSession<'_> {
    fn record(&self) -> Result<Value, StoreError> {
        if self.id.is_empty() || self.actor.is_empty() || self.expires_at <= self.now {
            return Err(StoreError::Invalid("invalid hosted access session".into()));
        }
        Ok(json!({
            "id": self.id,
            "actor_id": self.actor,
            "credential_epoch": self.credential_epoch,
            "active": true,
            "expires_at": self.expires_at,
            "created_at": self.timestamp,
            "last_activity": self.timestamp,
            "ip_address": self.ip_address,
        }))
    }
}

pub fn recent_totp_expiry(
    session: &Value,
    account: &Value,
    now: i64,
    maximum_age: i64,
) -> Option<i64> {
    if account["mfa_enabled"].as_bool() != Some(true) {
        return None;
    }
    let checked = session["mfa_verified_at"].as_i64()?;
    let expires = checked.checked_add(maximum_age)?;
    let current = vimbai_store::totp_session::factor_binding(account);
    (checked <= now
        && now < expires
        && session["mfa_factor_binding"].as_str() == Some(current.as_str()))
    .then_some(expires)
}

fn valid(record: &Value, actor: &str, credential_epoch: Option<&str>, now: i64) -> bool {
    field(record, "actor_id") == actor
        && record["credential_epoch"].as_str() == credential_epoch
        && record["active"].as_bool() == Some(true)
        && record["expires_at"]
            .as_i64()
            .is_some_and(|expiry| now < expiry)
}

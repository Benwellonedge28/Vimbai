//! Shared atomic session preconditions for the identity platform's verified TOTP flows.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

use crate::{read::field, RecordKind, StoreError};

pub(crate) const ACCOUNT: RecordKind = RecordKind::new("Account", "OWNS_ACCOUNT");

pub fn factor_binding(account: &Value) -> String {
    let evidence = json!([
        "vimbai.identity.mfa-binding.v1",
        account.get("id"),
        account.get("session_epoch"),
        account.get("password_hash"),
        account.get("mfa_enabled"),
        account.get("mfa_method"),
        account.get("mfa_secret"),
        account.get("mfa_epoch"),
    ]);
    sha256_hex(evidence.to_string().as_bytes())
}

/// The identity platform supplies a step it verified against the bound factor.
pub struct TotpSessionWrite<'a> {
    pub account_id: &'a str,
    pub factor_binding: &'a str,
    pub step: u64,
    pub challenge_expires_at: i64,
    pub session: &'a Value,
}

impl TotpSessionWrite<'_> {
    pub(crate) fn update(&self, mut account: Value) -> Result<Value, StoreError> {
        let now = vimbai_common::clock::unix_seconds()
            .and_then(|now| i64::try_from(now).ok())
            .ok_or_else(|| StoreError::Graph("identity clock unavailable".into()))?;
        let invalid = || {
            StoreError::Forbidden(
                "TOTP authentication authority changed or was already used".into(),
            )
        };
        if self.challenge_expires_at <= now
            || field(&account, "id") != self.account_id
            || account.get("book_id").is_some_and(|value| !value.is_null())
            || field(&account, "status") != "active"
            || account["mfa_enabled"].as_bool() != Some(true)
            || field(&account, "mfa_secret").is_empty()
            || factor_binding(&account) != self.factor_binding
            || matches!(account.get("mfa_last_step"), Some(value) if !value.is_null()
                && !value.as_u64().is_some_and(|step| self.step > step))
            || self.step == 0
            || field(self.session, "actor_id") != self.account_id
            || field(self.session, "id").is_empty()
            || self.session["mfa_factor_binding"].as_str() != Some(self.factor_binding)
            || self.session["mfa_verified_at"]
                .as_i64()
                .is_none_or(|checked| checked > now)
            || self.session["expires_at"]
                .as_i64()
                .is_none_or(|expires| now >= expires)
            || self.session["active"].as_bool() != Some(true)
            || self
                .session
                .get("book_id")
                .is_some_and(|value| !value.is_null())
            || self.session["credential_epoch"].as_str() != account["session_epoch"].as_str()
        {
            return Err(invalid());
        }
        account["mfa_last_step"] = json!(self.step);
        Ok(account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sqlite::SqliteGraph, Graph, PlatformRecords, AUTHENTICATED_SESSION};

    #[test]
    fn sqlite_commits_factor_step_and_session_together() {
        let graph = SqliteGraph::in_memory().unwrap();
        let accounts = PlatformRecords::new(&graph, ACCOUNT);
        let account = accounts.create(&json!({
            "id":"actor", "status":"active", "mfa_enabled":true, "mfa_secret":"fixture-secret", "session_epoch":"epoch"
        })).unwrap();
        let binding = factor_binding(&account);
        let now = i64::try_from(vimbai_common::clock::unix_seconds().unwrap()).unwrap();
        let make = |id| {
            json!({
                "id":id, "actor_id":"actor", "credential_epoch":"epoch", "active":true,
                "mfa_verified_at":now, "mfa_factor_binding":binding, "expires_at":now + 300
            })
        };
        let write = |session, step| {
            graph.store_create_totp_session(TotpSessionWrite {
                account_id: "actor",
                factor_binding: &binding,
                step,
                challenge_expires_at: now + 300,
                session,
            })
        };
        let first = make("first");
        let second = make("second");
        write(&first, 1).unwrap();
        assert!(matches!(write(&second, 1), Err(StoreError::Forbidden(_))));
        assert!(
            write(&first, 2).is_err(),
            "a failed session insert must leave the step unused"
        );
        write(&second, 2).unwrap();
        assert_eq!(accounts.get("actor").unwrap().unwrap()["mfa_last_step"], 2);
        assert!(PlatformRecords::new(&graph, AUTHENTICATED_SESSION)
            .get("second")
            .unwrap()
            .is_some());
    }
}

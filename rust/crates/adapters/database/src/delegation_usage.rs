//! Charge each ancestor quota and consume the command nonce inside journal commit.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

use crate::{
    journal_security::evidence_changed,
    read::{field, refused},
    BookScope, RecordKind, StoreError,
};

struct Quota {
    id: String,
    maximum: u64,
}

pub struct DelegationUse {
    book: String,
    actor: String,
    policy_revision: String,
    command_digest: String,
    nonce: String,
    ordinal: u64,
    quotas: Vec<Quota>,
}

pub(crate) struct DelegationWrite {
    pub(crate) counters: Vec<Value>,
    pub(crate) receipt: Value,
}

impl DelegationUse {
    /// Trusted application constructor after verifying the command proof and active policy.
    pub fn from_verified_proof(
        scope: &BookScope,
        policy_revision: &str,
        command_digest: &str,
        nonce: &str,
        ordinal: u64,
        quotas: impl IntoIterator<Item = (String, u64)>,
    ) -> Result<Self, StoreError> {
        let invalid = || refused("invalid delegated journal commit precondition");
        if ![policy_revision, command_digest, nonce]
            .iter()
            .all(|value| canonical_digest(value))
            || ordinal == 0
        {
            return Err(invalid());
        }
        let mut identities = BTreeSet::new();
        let quotas = quotas
            .into_iter()
            .map(|(id, maximum)| {
                if !canonical_digest(&id) || maximum == 0 || !identities.insert(id.clone()) {
                    return Err(invalid());
                }
                Ok(Quota { id, maximum })
            })
            .collect::<Result<Vec<_>, StoreError>>()?;
        if quotas.len() < 2 || quotas.last().is_none_or(|quota| ordinal > quota.maximum) {
            return Err(invalid());
        }
        Ok(Self {
            book: scope.book_id.clone(),
            actor: scope.user_id.clone(),
            policy_revision: policy_revision.to_owned(),
            command_digest: command_digest.to_owned(),
            nonce: nonce.to_owned(),
            ordinal,
            quotas,
        })
    }

    pub(crate) fn require_binding(
        &self,
        scope: &BookScope,
        revision: &str,
        command: &str,
    ) -> Result<(), StoreError> {
        if self.book != scope.book_id
            || self.actor != scope.user_id
            || self.policy_revision != revision
            || self.command_digest != command
        {
            return Err(StoreError::Forbidden(
                "delegation proof does not bind this journal decision".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn receipt_id(&self) -> String {
        address("vimbai.delegation-journal-use.v1", &self.book, &self.nonce)
    }

    pub(crate) fn require_issued(
        &self,
        now_micros: i64,
        mut read: impl FnMut(RecordKind, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        let invalid =
            || StoreError::Forbidden("delegation challenge is unavailable or expired".into());
        let row = read(crate::DELEGATION_JOURNAL_CHALLENGE, &self.nonce)?.ok_or_else(invalid)?;
        let now = u64::try_from(now_micros.div_euclid(1_000_000)).map_err(|_| invalid())?;
        if row.get("restored").is_some()
            || field(&row, "id") != self.nonce
            || field(&row, "book_id") != self.book
            || field(&row, "user_id") != self.actor
            || field(&row, "authority_revision") != self.policy_revision
            || field(&row, "command_sha256") != self.command_digest
            || row["issued_at"].as_u64().is_none_or(|issued| now < issued)
            || row["expires_at"]
                .as_u64()
                .is_none_or(|expires| now >= expires)
        {
            return Err(invalid());
        }
        Ok(())
    }

    pub(crate) fn plan(
        &self,
        journal: &Value,
        evidence: &Value,
        now_micros: i64,
        mut read: impl FnMut(RecordKind, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<DelegationWrite, StoreError> {
        self.require_issued(now_micros, &mut read)?;
        let receipt_id = self.receipt_id();
        if read(crate::DELEGATION_USE_RECEIPT, &receipt_id)?.is_some() {
            return Err(StoreError::Conflict(
                "delegation nonce was already consumed".into(),
            ));
        }
        let mut counters = Vec::with_capacity(self.quotas.len());
        for (index, quota) in self.quotas.iter().enumerate() {
            let id = address("vimbai.delegation-journal-quota.v1", &self.book, &quota.id);
            let previous = match read(crate::DELEGATION_QUOTA_COUNTER, &id)? {
                None => 0,
                Some(row) => {
                    if row.get("restored").is_some()
                        || field(&row, "book_id") != self.book
                        || field(&row, "quota_id") != quota.id
                        || row["maximum"].as_u64() != Some(quota.maximum)
                    {
                        return Err(evidence_changed());
                    }
                    row["used"].as_u64().ok_or_else(evidence_changed)?
                }
            };
            let next = previous
                .checked_add(1)
                .filter(|next| *next <= quota.maximum)
                .ok_or_else(|| StoreError::Conflict("delegation quota is exhausted".into()))?;
            if index + 1 == self.quotas.len() && next != self.ordinal {
                return Err(StoreError::Conflict(
                    "delegation operation does not follow its retained ordinal".into(),
                ));
            }
            counters.push(json!({
                "id": id, "book_id": self.book, "quota_id": quota.id, "used": next, "maximum": quota.maximum,
            }));
        }
        let ids: Vec<_> = self.quotas.iter().map(|quota| quota.id.as_str()).collect();
        let receipt = json!({
            "id": receipt_id, "book_id": self.book, "user_id": self.actor,
            "authority_revision": self.policy_revision, "command_sha256": self.command_digest,
            "ordinal": self.ordinal, "quota_ids": ids, "journal_id": field(journal, "id"),
            "journal_hash": field(journal, "entry_hash"), "journal_security_evidence_id": field(evidence, "id"),
        });
        Ok(DelegationWrite { counters, receipt })
    }

    pub(crate) fn verify_replay(
        &self,
        evidence: &Value,
        receipt: &Value,
    ) -> Result<(), StoreError> {
        let expected: Vec<_> = self.quotas.iter().map(|quota| quota.id.as_str()).collect();
        if receipt.get("restored").is_some()
            || field(receipt, "id") != self.receipt_id()
            || field(evidence, "delegation_use_id") != self.receipt_id()
            || field(receipt, "book_id") != self.book
            || field(receipt, "user_id") != self.actor
            || field(receipt, "authority_revision") != self.policy_revision
            || field(receipt, "command_sha256") != self.command_digest
            || receipt["ordinal"].as_u64() != Some(self.ordinal)
            || receipt["quota_ids"] != json!(expected)
            || field(receipt, "journal_id") != field(evidence, "journal_id")
            || field(receipt, "journal_hash") != field(evidence, "journal_hash")
            || field(receipt, "journal_security_evidence_id") != field(evidence, "id")
        {
            return Err(evidence_changed());
        }
        Ok(())
    }
}

fn canonical_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn address(purpose: &str, book: &str, item: &str) -> String {
    sha256_hex(json!([purpose, book, item]).to_string().as_bytes())
}

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if [
        crate::DELEGATION_USE_RECEIPT,
        crate::DELEGATION_QUOTA_COUNTER,
        crate::DELEGATION_JOURNAL_CHALLENGE,
    ]
    .contains(&kind)
    {
        return Err(StoreError::Forbidden(
            "delegation evidence must commit through the journal".into(),
        ));
    }
    Ok(())
}

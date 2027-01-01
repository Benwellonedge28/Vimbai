//! Non-secret identity and tenancy preconditions for native journal transactions.

use serde_json::Value;

use crate::{
    read::{field, refused},
    BookScope, RecordKind, StoreError,
};

#[derive(Clone)]
pub struct JournalRecordFence {
    kind: RecordKind,
    id: String,
    book_id: Option<String>,
    fields: Vec<(&'static str, Option<Value>)>,
}

impl JournalRecordFence {
    pub fn from_platform(
        kind: RecordKind,
        record: &Value,
        fields: &[&'static str],
    ) -> Result<Self, StoreError> {
        Self::from_record(kind, None, record, fields)
    }

    pub fn from_book(
        kind: RecordKind,
        book_id: &str,
        record: &Value,
        fields: &[&'static str],
    ) -> Result<Self, StoreError> {
        Self::from_record(kind, Some(book_id), record, fields)
    }

    fn from_record(
        kind: RecordKind,
        scope: Option<&str>,
        record: &Value,
        fields: &[&'static str],
    ) -> Result<Self, StoreError> {
        let id = field(record, "id");
        let book_id = record.get("book_id").and_then(Value::as_str);
        if id.is_empty() || book_id != scope || fields.is_empty() {
            return Err(refused("invalid journal admission evidence"));
        }
        Ok(Self {
            kind,
            id: id.to_owned(),
            book_id: scope.map(str::to_owned),
            fields: fields
                .iter()
                .map(|name| (*name, record.get(*name).cloned()))
                .collect(),
        })
    }

    pub(crate) fn kind(&self) -> RecordKind {
        self.kind
    }
    pub(crate) fn id(&self) -> &str {
        &self.id
    }
    pub(crate) fn book_id(&self) -> Option<&str> {
        self.book_id.as_deref()
    }

    pub(crate) fn require_current(&self, current: Option<Value>) -> Result<(), StoreError> {
        let current = current.ok_or_else(admission_changed)?;
        if field(&current, "id") != self.id
            || current.get("book_id").and_then(Value::as_str) != self.book_id.as_deref()
            || self
                .fields
                .iter()
                .any(|(key, value)| current.get(*key) != value.as_ref())
        {
            return Err(admission_changed());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct JournalAdmissionFence {
    actor: String,
    book: String,
    records: [JournalRecordFence; 4],
}

impl JournalAdmissionFence {
    /// Authorities supply the account, durable session, Book and membership in this order.
    pub fn from_verified_evidence(
        scope: &BookScope,
        identity: [JournalRecordFence; 2],
        tenancy: [JournalRecordFence; 2],
    ) -> Result<Self, StoreError> {
        let [account, session] = identity;
        let [book, membership] = tenancy;
        if account.id != scope.user_id
            || book.id != scope.book_id
            || book.book_id.as_deref() != Some(scope.book_id.as_str())
            || membership
                .book_id
                .as_deref()
                .is_some_and(|id| id != scope.book_id)
        {
            return Err(refused("journal admission scope changed"));
        }
        Ok(Self {
            actor: scope.user_id.clone(),
            book: scope.book_id.clone(),
            records: [account, session, book, membership],
        })
    }

    pub fn require_scope(&self, scope: &BookScope) -> Result<(), StoreError> {
        if self.actor != scope.user_id || self.book != scope.book_id {
            return Err(admission_changed());
        }
        Ok(())
    }

    /// Read the opaque session identifier from the verified admission evidence.
    pub fn session_id(&self) -> &str {
        self.records[1].id()
    }

    /// Require a durable membership bound to the same Book and owning organisation.
    pub fn require_ownership(
        &self,
        scope: &BookScope,
        organisation: Option<&str>,
    ) -> Result<(), StoreError> {
        self.require_scope(scope)?;
        let book = &self.records[2];
        let membership = &self.records[3];
        let captured = |record: &JournalRecordFence, key| {
            record
                .fields
                .iter()
                .find(|(field, _)| *field == key)
                .and_then(|(_, value)| value.as_ref())
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let book_org = captured(book, "organisation_id");
        if book_org.as_deref().filter(|org| !org.is_empty()) != organisation
            || captured(membership, "member_user_id").as_deref() != Some(scope.user_id.as_str())
            || captured(membership, "status").as_deref() != Some("active")
            || match organisation {
                Some(org) => {
                    membership.kind.label != "OrganizationMembership"
                        || membership.book_id.is_some()
                        || captured(membership, "organisation_id").as_deref() != Some(org)
                }
                None => {
                    membership.kind.label != "SyncMembership"
                        || membership.book_id.as_deref() != Some(scope.book_id.as_str())
                }
            }
        {
            return Err(admission_changed());
        }
        Ok(())
    }

    pub(crate) fn records(&self) -> &[JournalRecordFence; 4] {
        &self.records
    }
}

fn admission_changed() -> StoreError {
    StoreError::Forbidden("journal identity or membership is no longer authorised".into())
}

/// Encode narrow vote evidence for storage. Only row addresses and the digest
/// of the asserted fields survive the initial authenticated request.
pub(crate) fn capture_review_vote(admission: &JournalAdmissionFence) -> Result<Value, StoreError> {
    use serde_json::json;
    let records = admission.records();
    let assurance = records[0]
        .fields
        .iter()
        .any(|(field, _)| *field == "mfa_epoch");
    let rules = reviewer_rules(records[3].kind().label, assurance)?;
    let captures = records
        .iter()
        .zip(rules)
        .map(|(record, rule)| {
            if record.kind().label != rule.kind
                || record.book_id().is_some() != rule.book_scoped
                || !record
                    .fields
                    .iter()
                    .map(|(key, _)| *key)
                    .eq(rule.fields.iter().copied())
            {
                return Err(admission_changed());
            }
            let values = record
                .fields
                .iter()
                .map(|(_, value)| value.as_ref())
                .collect::<Vec<_>>();
            Ok(json!({"id": record.id(), "digest": digest_review_fields(&values)?}))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    Ok(
        json!({"membership_kind": records[3].kind().label, "records": captures, "assurance_fence": assurance}),
    )
}

/// Verify the exact account, session, Book and membership used when voting.
/// The reader must keep these rows stable for the duration of the journal write.
pub(crate) fn verify_review_vote(
    evidence: &Value,
    reviewer: &str,
    book: &str,
    read: &mut impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
) -> Result<i64, StoreError> {
    let assurance = match evidence.get("assurance_fence") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(admission_changed)?,
    };
    let rules = reviewer_rules(field(evidence, "membership_kind"), assurance)?;
    let captures = evidence["records"]
        .as_array()
        .filter(|rows| rows.len() == rules.len())
        .ok_or_else(admission_changed)?;
    let mut session_deadline = None;
    for (capture, rule) in captures.iter().zip(rules) {
        let id = field(capture, "id");
        if id.is_empty()
            || (rule.kind == crate::PERSON.label && id != reviewer)
            || (rule.kind == "SyncBook" && id != book)
        {
            return Err(admission_changed());
        }
        let row =
            read(rule.kind, rule.book_scoped.then_some(book), id)?.ok_or_else(admission_changed)?;
        let values = rule
            .fields
            .iter()
            .map(|key| row.get(*key))
            .collect::<Vec<_>>();
        if digest_review_fields(&values)? != field(capture, "digest") {
            return Err(admission_changed());
        }
        if rule.kind == crate::AUTHENTICATED_SESSION.label {
            if row["active"].as_bool() != Some(true) || field(&row, "actor_id") != reviewer {
                return Err(admission_changed());
            }
            session_deadline = row["expires_at"]
                .as_i64()
                .and_then(|seconds| seconds.checked_mul(1_000_000));
        }
    }
    session_deadline.ok_or_else(admission_changed)
}

struct ReviewRow {
    kind: &'static str,
    book_scoped: bool,
    fields: &'static [&'static str],
}

fn reviewer_rules(membership_kind: &str, assurance: bool) -> Result<[ReviewRow; 4], StoreError> {
    let membership = match membership_kind {
        "OrganizationMembership" => ReviewRow {
            kind: "OrganizationMembership",
            book_scoped: false,
            fields: &["member_user_id", "organisation_id", "role", "status"],
        },
        "SyncMembership" => ReviewRow {
            kind: "SyncMembership",
            book_scoped: true,
            fields: &["member_user_id", "role", "status"],
        },
        _ => return Err(admission_changed()),
    };
    Ok([
        ReviewRow {
            kind: crate::PERSON.label,
            book_scoped: false,
            fields: if assurance {
                &["status", "session_epoch", "mfa_epoch"]
            } else {
                &["status", "session_epoch"]
            },
        },
        ReviewRow {
            kind: crate::AUTHENTICATED_SESSION.label,
            book_scoped: false,
            fields: if assurance {
                &[
                    "active",
                    "actor_id",
                    "credential_epoch",
                    "expires_at",
                    "mfa_verified_at",
                    "mfa_factor_binding",
                ]
            } else {
                &["active", "actor_id", "credential_epoch", "expires_at"]
            },
        },
        ReviewRow {
            kind: "SyncBook",
            book_scoped: true,
            fields: &["organisation_id"],
        },
        membership,
    ])
}

fn digest_review_fields(values: &[Option<&Value>]) -> Result<String, StoreError> {
    // Preserve the distinction between an absent field and explicit JSON null.
    let tagged = values
        .iter()
        .map(|value| (value.is_some(), *value))
        .collect::<Vec<_>>();
    let encoded = serde_json::to_vec(&tagged).map_err(|_| admission_changed())?;
    Ok(vimbai_common::hash::sha256_hex(&encoded))
}

#[cfg(test)]
mod scope_fence_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn record_fence_checks_the_returned_identity_and_book_besides_captured_fields() {
        let kind = RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP");
        let row = json!({"id":"member","book_id":"book","role":"owner","status":"active"});
        let fence = JournalRecordFence::from_book(kind, "book", &row, &["role", "status"]).unwrap();
        assert!(fence.require_current(Some(row.clone())).is_ok());

        for (name, wrong) in [
            ("id", "another-member"),
            ("book_id", "another-book"),
            ("status", "inactive"),
        ] {
            let mut changed = row.clone();
            changed[name] = json!(wrong);
            assert!(matches!(
                fence.require_current(Some(changed)),
                Err(StoreError::Forbidden(_))
            ));
        }
        assert!(fence.require_current(None).is_err());
    }
}

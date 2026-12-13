#![forbid(unsafe_code)]

use std::{collections::BTreeSet, num::NonZeroUsize};

use serde_json::{json, Map, Value};
use vimbai_abac::{AbacStore, Effect, Rule};
use vimbai_rbac::{RbacStore, Role};
use vimbai_service_security::{
    context::{
        action::Action, actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, policy_snapshot::PolicySnapshot,
        provenance::Provenance, resource::Resource,
    },
    enforcement::operation_binding::recheck_protected,
    evaluation::{
        evaluate_protected, AuthoritySnapshot, BookRule, DecisionReason, EvaluationBudget,
        Obligation, ProtectedRequest, Verdict,
    },
    foundation::errors::SecurityError,
};
use vimbai_store::BookScope;

const NOW: i64 = 110_000_000;

fn context() -> SecurityContext {
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("actor".into()).unwrap(),
        Provenance::HostedAccessToken,
        100,
        200,
    )
    .unwrap();
    let book = Book::from_tenancy(
        BookScope::new("actor", "book"),
        "book",
        Organisation::from_tenancy(Some("org".into())).unwrap(),
    )
    .unwrap();
    SecurityContext::from_admission(authentication, book, None, None, 110).unwrap()
}

fn grants() -> RbacStore {
    let mut rbac = RbacStore::new();
    rbac.create_role(Role::new("poster", "org", "poster", &["journal:post"]))
        .unwrap();
    rbac.assign("grant", "actor", "org", "poster", "issuer", NOW, NOW + 2)
        .unwrap();
    rbac
}

fn book_rule() -> BookRule {
    BookRule {
        resource_type: "journal".into(),
        ..BookRule::default()
    }
}

fn budget(rules: usize) -> EvaluationBudget {
    EvaluationBudget {
        rules: NonZeroUsize::new(rules).unwrap(),
        decimal_digits: NonZeroUsize::new(32).unwrap(),
    }
}

#[test]
fn decimal_rule_enforcement_rejects_rounded_or_missing_attributes() {
    let context = context();
    let resource = Resource::new("book".into(), "journal-1".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let rbac = grants();
    let mut abac = AbacStore::new().with_default_effect(Effect::Allow);
    abac.add_rule(Rule::new(
        "limit",
        "org",
        "journal",
        "limit",
        "amount",
        ">",
        json!("9007199254740992.00"),
        Effect::Deny,
    ))
    .unwrap();
    let revision = PolicySnapshot::from_authority("book".into(), "rev1".into()).unwrap();
    let book = [book_rule()];
    let authority = AuthoritySnapshot {
        organisation: Some("org"),
        revision: &revision,
        valid_until_unix_seconds: None,
        rbac: &rbac,
        abac: &abac,
        book_rules: &book,
        classification: None,
    };
    let decimals = BTreeSet::from(["amount".to_owned()]);
    let decide = |value: Option<Value>, rules| {
        let mut attributes = Map::new();
        if let Some(value) = value {
            attributes.insert("amount".into(), value);
        }
        let request = ProtectedRequest::from_executor(
            "journal",
            &resource,
            &action,
            b"trusted command",
            &attributes,
            &decimals,
        )
        .unwrap();
        evaluate_protected(&context, &request, &authority, budget(rules), NOW).unwrap()
    };
    assert_eq!(
        decide(Some(json!("9007199254740992.01")), 2).verdict(),
        Verdict::Deny
    );
    assert_eq!(
        decide(Some(json!("9007199254740992.00")), 2).verdict(),
        Verdict::Permit
    );
    assert_eq!(
        decide(Some(json!(1.25)), 2).verdict(),
        Verdict::Indeterminate
    );
    assert_eq!(
        decide(None, 2).reason(),
        Some(DecisionReason::InvalidEvidence)
    );
    assert_eq!(
        decide(Some(json!("1.23")), 1).reason(),
        Some(DecisionReason::EvaluationBudgetExhausted)
    );
}

#[test]
fn a_foreign_role_in_the_authority_snapshot_never_grants() {
    let context = context();
    let resource = Resource::new("book".into(), "journal-1".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"journal",
        &attributes,
        &decimals,
    )
    .unwrap();
    let mut rbac = RbacStore::new();
    rbac.create_role(Role::new(
        "foreign",
        "other-org",
        "poster",
        &["journal:post"],
    ))
    .unwrap();
    rbac.create_role(Role::new("local", "org", "clerk", &[]).inheriting("foreign"))
        .unwrap();
    rbac.assign("grant", "actor", "org", "local", "issuer", NOW, 0)
        .unwrap();
    let abac = AbacStore::new().with_default_effect(Effect::Allow);
    let revision = PolicySnapshot::from_authority("book".into(), "rev1".into()).unwrap();
    let book = [book_rule()];
    let authority = AuthoritySnapshot {
        organisation: Some("org"),
        revision: &revision,
        valid_until_unix_seconds: None,
        rbac: &rbac,
        abac: &abac,
        book_rules: &book,
        classification: None,
    };
    assert_eq!(
        evaluate_protected(&context, &request, &authority, budget(2), NOW)
            .unwrap()
            .verdict(),
        Verdict::Indeterminate
    );
}

#[test]
fn rechecking_requires_current_grants_and_unchanged_command() {
    let context = context();
    let resource = Resource::new("book".into(), "journal-1".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::from_iter([("department".to_owned(), json!("head-office"))]);
    let decimals = BTreeSet::new();
    let request = |bytes| {
        ProtectedRequest::from_executor(
            "journal",
            &resource,
            &action,
            bytes,
            &attributes,
            &decimals,
        )
        .unwrap()
    };
    let rbac = grants();
    let mut abac = AbacStore::new().with_default_effect(Effect::Allow);
    abac.add_rule(Rule::new(
        "approval",
        "org",
        "journal",
        "review",
        "department",
        "==",
        json!("head-office"),
        Effect::RequireApproval,
    ))
    .unwrap();
    let revision = PolicySnapshot::from_authority("book".into(), "rev1".into()).unwrap();
    let book = [book_rule()];
    let authority = AuthoritySnapshot {
        organisation: Some("org"),
        revision: &revision,
        valid_until_unix_seconds: None,
        rbac: &rbac,
        abac: &abac,
        book_rules: &book,
        classification: None,
    };
    let original =
        evaluate_protected(&context, &request(b"before"), &authority, budget(2), NOW).unwrap();
    assert_eq!(original.verdict(), Verdict::ApprovalRequired);
    assert_eq!(original.obligations(), &[Obligation::Approval]);
    assert!(matches!(
        recheck_protected(
            &original,
            &context,
            &request(b"changed"),
            &authority,
            budget(2),
            NOW
        ),
        Err(SecurityError::OperationChanged)
    ));
    let expired = recheck_protected(
        &original,
        &context,
        &request(b"before"),
        &authority,
        budget(2),
        NOW + 2,
    )
    .unwrap();
    assert_eq!(expired.verdict(), Verdict::Deny);
    assert_eq!(
        expired.reason(),
        Some(DecisionReason::BaselinePermissionMissing)
    );
}

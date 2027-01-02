#![forbid(unsafe_code)]
//! The acceptance cases of `rust/crates/platform/access-control/ACCESS-CONTROL-CONTRACT.md`, run.
//!
//! The contract joins the two permission models: a role grant (RBAC) and the rules on what is being done (ABAC). It says
//! no parent crate is built for the join, because the security evaluator already composes them; so the cases are run
//! against that evaluator, `evaluate_protected`, and the recheck made just before an effect, `recheck_protected`.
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
        Obligation, ProtectedDecision, ProtectedRequest, Verdict,
    },
};
use vimbai_store::BookScope;

const NOW: i64 = 110_000_000;

/// A signed-in person inside one Book, optionally of an organisation.
fn inside(book: &str, organisation: Option<&str>) -> SecurityContext {
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("actor".into()).unwrap(),
        Provenance::HostedAccessToken,
        100,
        200,
    )
    .unwrap();
    let book = Book::from_tenancy(
        BookScope::new("actor", book),
        book,
        Organisation::from_tenancy(organisation.map(str::to_owned)).unwrap(),
    )
    .unwrap();
    SecurityContext::from_admission(authentication, book, None, None, 110).unwrap()
}

/// A poster's role in one namespace, granted to the actor.
fn poster_in(namespace: &str) -> RbacStore {
    let mut rbac = RbacStore::new();
    rbac.create_role(Role::new("poster", namespace, "poster", &["journal:post"]))
        .unwrap();
    rbac.assign("grant", "actor", namespace, "poster", "issuer", NOW, 0)
        .unwrap();
    rbac
}

fn budget() -> EvaluationBudget {
    EvaluationBudget {
        rules: NonZeroUsize::new(8).unwrap(),
        decimal_digits: NonZeroUsize::new(32).unwrap(),
    }
}

struct Case {
    context: SecurityContext,
    book: String,
    organisation: Option<String>,
    revision: PolicySnapshot,
    rbac: RbacStore,
    abac: AbacStore,
    rules: Vec<BookRule>,
}

impl Case {
    /// A Book of an organisation, a poster there, and attribute rules that allow by default.
    fn organisation() -> Self {
        Self::of("book", Some("org"), poster_in("org"))
    }

    fn of(book: &str, organisation: Option<&str>, rbac: RbacStore) -> Self {
        Case {
            context: inside(book, organisation),
            book: book.to_owned(),
            organisation: organisation.map(str::to_owned),
            revision: PolicySnapshot::from_authority(book.into(), "rev1".into()).unwrap(),
            rbac,
            abac: AbacStore::new().with_default_effect(Effect::Allow),
            rules: vec![BookRule {
                resource_type: "journal".into(),
                ..BookRule::default()
            }],
        }
    }

    fn authority(&self) -> AuthoritySnapshot<'_> {
        AuthoritySnapshot {
            organisation: self.organisation.as_deref(),
            revision: &self.revision,
            valid_until_unix_seconds: None,
            rbac: &self.rbac,
            abac: &self.abac,
            book_rules: &self.rules,
            classification: None,
        }
    }

    fn decide(&self, attributes: &Map<String, Value>) -> ProtectedDecision {
        let resource = Resource::new(self.book.clone(), "journal-1".into()).unwrap();
        let action = Action::new("post".into()).unwrap();
        let decimals = BTreeSet::new();
        let request = ProtectedRequest::from_executor(
            "journal",
            &resource,
            &action,
            b"post one entry",
            attributes,
            &decimals,
        )
        .unwrap();
        evaluate_protected(&self.context, &request, &self.authority(), budget(), NOW).unwrap()
    }
}

fn department(name: &str) -> Map<String, Value> {
    Map::from_iter([("department".to_owned(), json!(name))])
}

#[test]
fn a_member_with_the_role_and_the_rules_allowing_is_permitted_for_that_book_alone() {
    let case = Case::organisation();
    let decision = case.decide(&department("sales"));
    assert_eq!(decision.verdict(), Verdict::Permit);
    assert!(decision.obligations().is_empty());
}

#[test]
fn changing_only_the_book_borrows_no_permission() {
    // a Book of nobody's organisation keeps its roles in its own namespace
    let granted = Case::of("book-a", None, poster_in("vimbai.book:book-a"));
    assert_eq!(
        granted.decide(&department("sales")).verdict(),
        Verdict::Permit
    );

    // the same person and the same role catalogue, asked about another Book
    let mut borrowed = Case::of("book-b", None, poster_in("vimbai.book:book-a"));
    borrowed.revision = PolicySnapshot::from_authority("book-b".into(), "rev1".into()).unwrap();
    let decision = borrowed.decide(&department("sales"));
    assert_ne!(
        decision.verdict(),
        Verdict::Permit,
        "{:?}",
        decision.reason()
    );
}

#[test]
fn a_missing_required_attribute_and_a_pending_approval_are_told_apart_from_a_refusal() {
    let mut case = Case::organisation();
    case.abac
        .add_rule(Rule::new(
            "head-office-review",
            "org",
            "journal",
            "review",
            "department",
            "==",
            json!("head-office"),
            Effect::RequireApproval,
        ))
        .unwrap();
    let pending = case.decide(&department("head-office"));
    assert_eq!(pending.verdict(), Verdict::ApprovalRequired);
    assert_eq!(pending.obligations(), &[Obligation::Approval]);

    let missing = case.decide(&Map::new());
    assert_ne!(missing.verdict(), Verdict::Permit);
    assert_ne!(missing.verdict(), pending.verdict());
}

#[test]
fn an_applicable_deny_wins_over_the_grant_and_a_deny_for_something_else_does_not_apply() {
    let mut case = Case::organisation();
    case.abac
        .add_rule(Rule::new(
            "no-branch-posting",
            "org",
            "journal",
            "branch",
            "department",
            "==",
            json!("branch"),
            Effect::Deny,
        ))
        .unwrap();
    case.abac
        .add_rule(Rule::new(
            "no-invoice-edits",
            "org",
            "invoice",
            "frozen",
            "department",
            "==",
            json!("sales"),
            Effect::Deny,
        ))
        .unwrap();
    assert_eq!(case.decide(&department("branch")).verdict(), Verdict::Deny);
    assert_eq!(
        case.decide(&department("sales")).verdict(),
        Verdict::Permit,
        "the invoice rule is about invoices"
    );
}

#[test]
fn a_person_without_the_role_is_refused_whatever_the_rules_allow() {
    let mut rbac = RbacStore::new();
    rbac.create_role(Role::new("clerk", "org", "clerk", &["journal:read"]))
        .unwrap();
    rbac.assign("grant", "actor", "org", "clerk", "issuer", NOW, 0)
        .unwrap();
    let case = Case::of("book", Some("org"), rbac);
    let decision = case.decide(&department("sales"));
    assert_eq!(decision.verdict(), Verdict::Deny);
    assert_eq!(
        decision.reason(),
        Some(DecisionReason::BaselinePermissionMissing)
    );
}

#[test]
fn a_role_revoked_after_the_decision_stops_the_effect_at_the_recheck() {
    let mut case = Case::organisation();
    let original = case.decide(&department("sales"));
    assert_eq!(original.verdict(), Verdict::Permit);

    case.rbac.revoke("grant").unwrap();
    let resource = Resource::new("book".into(), "journal-1".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = department("sales");
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"post one entry",
        &attributes,
        &decimals,
    )
    .unwrap();
    let current = recheck_protected(
        &original,
        &case.context,
        &request,
        &case.authority(),
        budget(),
        NOW,
    )
    .unwrap();
    assert_eq!(current.verdict(), Verdict::Deny);
}

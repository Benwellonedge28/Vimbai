#![forbid(unsafe_code)]

use vimbai_service_security::{
    context::{
        action::Action, actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, policy_snapshot::PolicySnapshot,
        provenance::Provenance, resource::Resource, transaction_context::TransactionContext,
    },
    foundation::errors::SecurityError,
};
use vimbai_store::BookScope;

fn authentication() -> AuthenticationEvidence {
    AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("actor".into()).unwrap(),
        Provenance::HostedAccessToken,
        100,
        200,
    )
    .unwrap()
}

fn book(
    requested_user: &str,
    requested_book: &str,
    resolved_book: &str,
) -> Result<Book, SecurityError> {
    Book::from_tenancy(
        BookScope::new(requested_user, requested_book),
        resolved_book,
        Organisation::from_tenancy(Some("org-a".into()))?,
    )
}

#[test]
fn admission_requires_the_same_actor_and_book_and_a_current_credential() {
    assert!(matches!(
        book("actor", "book-a", "book-b"),
        Err(SecurityError::ScopeMismatch)
    ));
    let different_actor = book("other-user", "book-a", "book-a").unwrap();
    assert!(matches!(
        SecurityContext::from_admission(authentication(), different_actor, None, None, 150),
        Err(SecurityError::ScopeMismatch)
    ));
    let admitted_book = book("actor", "book-a", "book-a").unwrap();
    let context =
        SecurityContext::from_admission(authentication(), admitted_book, None, None, 150).unwrap();
    assert_eq!(context.actor().id(), "actor");
    assert_eq!(context.organisation().id(), Some("org-a"));
    assert!(context.device().is_none());
    assert!(context.network().is_none());
    assert!(context.require_current(199).is_ok());
    assert_eq!(
        context.require_current(200),
        Err(SecurityError::AuthenticationExpired)
    );
    assert_eq!(
        context.require_current(99),
        Err(SecurityError::AuthenticationExpired)
    );
}

#[test]
fn transaction_binding_rejects_other_books_bytes_and_policy_revisions() {
    let admitted_book = book("actor", "book-a", "book-a").unwrap();
    let context =
        SecurityContext::from_admission(authentication(), admitted_book, None, None, 150).unwrap();
    let resource = Resource::new("book-a".into(), "journal".into()).unwrap();
    let elsewhere = Resource::new("book-b".into(), "journal".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let snapshot = PolicySnapshot::from_authority("book-a".into(), "revision-1".into()).unwrap();
    assert!(matches!(
        TransactionContext::for_actor(
            &context,
            elsewhere,
            action.clone(),
            snapshot.clone(),
            b"command",
            150,
        ),
        Err(SecurityError::ScopeMismatch)
    ));

    let bound = TransactionContext::for_actor(
        &context,
        resource.clone(),
        action.clone(),
        snapshot.clone(),
        b"command",
        150,
    )
    .unwrap();
    assert_eq!(bound.subject().id(), "actor");
    assert!(bound
        .require_same_operation(&context, &resource, &action, &snapshot, b"command", 160)
        .is_ok());
    assert_eq!(
        bound.require_same_operation(&context, &resource, &action, &snapshot, b"changed", 160),
        Err(SecurityError::OperationChanged)
    );
    let current = PolicySnapshot::from_authority("book-a".into(), "revision-2".into()).unwrap();
    assert_eq!(
        bound.require_same_operation(&context, &resource, &action, &current, b"command", 160),
        Err(SecurityError::PolicySnapshotChanged)
    );
    let renewed = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("actor".into()).unwrap(),
        Provenance::HostedAccessToken,
        190,
        300,
    )
    .unwrap();
    let new_session = SecurityContext::from_admission(
        renewed,
        book("actor", "book-a", "book-a").unwrap(),
        None,
        None,
        210,
    )
    .unwrap();
    assert_eq!(
        bound.require_same_operation(&new_session, &resource, &action, &snapshot, b"command", 210),
        Err(SecurityError::AuthenticationExpired)
    );
}

#[test]
fn public_context_diagnostics_contain_only_service_generated_metadata() {
    use vimbai_service_security::diagnostics::reporting::public_diagnostic;

    let diagnostic = public_diagnostic(SecurityError::ScopeMismatch);
    assert_eq!(diagnostic["code"], "security.scope_mismatch");
    assert_eq!(diagnostic["recovery_action"], "check_book_access");
    assert!(diagnostic["correlation_id"]
        .as_str()
        .is_some_and(|id| !id.is_empty()));
    assert_eq!(diagnostic.as_object().unwrap().len(), 5);
}

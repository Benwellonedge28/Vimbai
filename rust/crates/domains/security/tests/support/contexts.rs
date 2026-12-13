use vimbai_service_security::{
    context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, provenance::Provenance,
    },
    key_policy::security_domains::KeyDomain,
};
use vimbai_store::BookScope;

pub fn authenticated_actor(domain: &KeyDomain, actor: &str) -> SecurityContext {
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity(actor.to_owned()).unwrap(),
        Provenance::LocalAuthentication,
        90,
        150,
    )
    .unwrap();
    let book = Book::from_tenancy(
        BookScope::new(actor, domain.book_id()),
        domain.book_id(),
        Organisation::from_tenancy(domain.organisation_id().map(str::to_owned)).unwrap(),
    )
    .unwrap();
    SecurityContext::from_admission(authentication, book, None, None, 110).unwrap()
}

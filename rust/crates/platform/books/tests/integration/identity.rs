//! Identity saying who a person is does not say they may read a Book; that is Tenancy's and Security's answer.

use vimbai_books::contracts::identity_provider::{IdentityProvider, Subject};
use vimbai_books::contracts::Outcome;
use vimbai_books::membership::access_context::resolve;

struct Known;

impl IdentityProvider for Known {
    fn subject(&self, _: &str) -> Outcome<Subject> {
        Outcome::Qualified(Subject {
            id: "person-1".into(),
            kind: "person".into(),
        })
    }
}

#[test]
fn knowing_a_person_is_not_permission() {
    assert!(Known.subject("b").is_qualified());
    assert!(resolve("person-1", Some("org-1"), false).is_err());
}

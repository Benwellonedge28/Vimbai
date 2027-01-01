//! Defences across the public face: an approval for an earlier edition does not approve the current one, and every adversarial amount
//! text is refused.

#![forbid(unsafe_code)]

use serde_json::Value;
use vimbai_ledger_core::security_contracts::approval_binding::{approves_edition, EditionApproval};
use vimbai_ledger_core::validation::financial::amounts::{read_amount, GivenAmount};

#[test]
fn an_expired_approval_does_not_approve_the_current_edition() {
    let approval = EditionApproval {
        decision: "d-1".into(),
        operation: "op-1".into(),
        edition: 1,
    };
    assert!(!approves_edition(&approval, "op-1", 2));
}

#[test]
fn every_adversarial_amount_is_refused() {
    let held: Value =
        serde_json::from_str(include_str!("../test_vectors/adversarial/vectors.json"))
            .expect("the vectors read");
    for one in held["vectors"].as_array().expect("a list") {
        let text = one["amount"].as_str().expect("text");
        let read = read_amount(Some(text));
        assert!(
            matches!(
                read,
                GivenAmount::Unreadable(_) | GivenAmount::TooManyPlaces(_)
            ),
            "{}: {} was read as {read:?}",
            one["id"],
            one["why"]
        );
    }
}

//! Offline work across the public face: pending work restored under a device whose authority has moved on is not posted and does not
//! become a writer, and positions in different streams never compare.

#![forbid(unsafe_code)]

use serde_json::Value;
use vimbai_ledger_core::offline_contracts::authority_model::{standing, OfflineStanding};
use vimbai_ledger_core::offline_contracts::delegated_authority_evidence::{
    still_covers, Delegation,
};
use vimbai_ledger_core::offline_contracts::recovery_evidence::{restored, Pending};
use vimbai_ledger_core::transaction::ordering::{compare, StreamPosition};

#[test]
fn restored_pending_work_under_stale_authority_is_not_posted() {
    let pending = [Pending {
        original_operation: "op-7".into(),
        device: "phone-a".into(),
        sent: false,
    }];
    let back = restored(&pending, "phone-a");
    assert!(!back[0].0.sent);
    let grant = Delegation {
        book: "b".into(),
        operation: "sale".into(),
        edition: 1,
        valid_until: 100,
    };
    let allowed = still_covers(&grant, "b", "sale", 2, 50);
    assert!(!allowed);
    assert_eq!(standing(allowed, false, None), None);
    assert_ne!(
        standing(true, false, None),
        Some(OfflineStanding::Committed)
    );
}

#[test]
fn every_stream_position_pair_orders_as_the_vectors_say() {
    let held: Value =
        serde_json::from_str(include_str!("../test_vectors/distributed/vectors.json"))
            .expect("the vectors read");
    let at = |value: &Value| StreamPosition {
        stream: value[0].as_str().expect("a stream").to_owned(),
        at: value[1].as_u64().expect("a place"),
    };
    for one in held["vectors"].as_array().expect("a list") {
        let said = match compare(&at(&one["a"]), &at(&one["b"])) {
            None => "incomparable",
            Some(std::cmp::Ordering::Less) => "before",
            Some(std::cmp::Ordering::Greater) => "after",
            Some(std::cmp::Ordering::Equal) => "same",
        };
        assert_eq!(said, one["order"], "{}", one["id"]);
    }
}

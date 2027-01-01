//! Old histories across the public face: every entry stamped before format 1, in the historical vectors worked out separately, still gets
//! exactly its old stamp, linked to the one before.

#![forbid(unsafe_code)]

use serde_json::Value;
use vimbai_ledger_core::integrity::hash_chains::legacy::legacy_stamp;

#[test]
fn every_old_stamp_is_reproduced_exactly() {
    let held: Value = serde_json::from_str(include_str!("../test_vectors/historical/vectors.json"))
        .expect("the vectors read");
    assert_eq!(held["version"], 1);
    let mut before = held["genesis"].as_str().expect("a genesis").to_owned();
    let vectors = held["vectors"].as_array().expect("a list");
    assert_eq!(vectors.len(), 3);
    for one in vectors {
        assert_eq!(one["prev_hash"].as_str(), Some(before.as_str()));
        let stamp = legacy_stamp(&before, &one["entry"]).expect("a stamp");
        assert_eq!(
            Some(stamp.as_str()),
            one["entry_hash"].as_str(),
            "{}",
            one["entry"]["id"]
        );
        before = stamp;
    }
}

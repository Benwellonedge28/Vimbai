#![forbid(unsafe_code)]
//! The format 1 golden vectors in `test_vectors/canonicalisation/`, worked out by an encoder written from the specification and not
//! from this crate, must be reproduced byte for byte: each stamp, and each link to the one before.

use serde_json::Value;
use vimbai_ledger_core::integrity::hash_chains::stored_journal::stamp_stored;

#[test]
fn every_format_one_golden_vector_is_reproduced_exactly() {
    let text = include_str!("../test_vectors/canonicalisation/format-one-journal.json");
    let held: Value = serde_json::from_str(text).expect("the vectors read");
    let vectors = held["vectors"].as_array().expect("a list of vectors");
    assert_eq!(vectors.len(), 3);
    let mut before = "0".repeat(64);
    for one in vectors {
        assert_eq!(one["prev_hash"].as_str(), Some(before.as_str()));
        let stamp = stamp_stored(&before, &one["entry"]).expect("a stamp");
        assert_eq!(
            Some(stamp.as_str()),
            one["entry_hash"].as_str(),
            "{}",
            one["entry"]["id"]
        );
        before = stamp;
    }
}

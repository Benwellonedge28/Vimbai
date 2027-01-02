//! Canonical bytes across the public face: the way an entry happens to be written out does not change its stamp, and anything that
//! changes what the entry says does.

#![forbid(unsafe_code)]

use serde_json::Value;
use vimbai_ledger_core::integrity::hash_chains::stored_journal::stamp_stored;

#[test]
fn every_pair_is_stamped_the_same_or_differently_as_the_vectors_say() {
    let held: Value = serde_json::from_str(include_str!(
        "../test_vectors/canonicalisation/vectors.json"
    ))
    .expect("the vectors read");
    assert_eq!(held["version"], 1);
    let cases = held["cases"].as_array().expect("a list of cases");
    assert_eq!(cases.len(), 6);
    let before = "0".repeat(64);
    for one in cases {
        let stamp = |side: &str| stamp_stored(&before, &one[side]).expect("a stamp");
        let same = one["same"].as_bool().expect("same or not");
        assert_eq!(
            stamp("a") == stamp("b"),
            same,
            "{}: {}",
            one["id"],
            one["about"]
        );
    }
}

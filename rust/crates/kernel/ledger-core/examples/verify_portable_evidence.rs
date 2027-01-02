//! An example of checking evidence brought from another system. Run with `cargo run -p vimbai-ledger-core --example verify_portable_evidence`.
//! A bundle whose totals look right but that lacks the original record's evidence does not support the claim.

#![forbid(unsafe_code)]

use vimbai_ledger_core::interoperability::evidence_bundle::EvidenceItem;
use vimbai_ledger_core::verification::evidence_bundle_verifier::{supports, Needed};

fn main() {
    let item = |kind: &str| EvidenceItem {
        kind: kind.into(),
        issuer: "ledger".into(),
        book: "shop".into(),
        edition: 1,
    };
    let bundle = vec![(item("totals"), true)];
    let needed = [
        Needed {
            kind: "totals",
            issuer: "ledger",
            edition: 1,
        },
        Needed {
            kind: "original-record",
            issuer: "ledger",
            edition: 1,
        },
    ];
    let result = supports(&bundle, &needed);
    println!("bundle with totals only: {result:?}");
    assert_eq!(result, Err(vec!["original-record".to_owned()]));
}

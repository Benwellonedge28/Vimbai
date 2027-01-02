//! Racing work across the public face: every order in the concurrency vectors gives the hand-worked answers, and of two reversals of one
//! entry only the first is accepted.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use serde_json::Value;
use vimbai_ledger_core::concurrency_contracts::concurrent_period_closure::{replay, Step};
use vimbai_ledger_core::concurrency_contracts::concurrent_reversal::accept_reversal;

#[test]
fn every_commit_order_gives_the_hand_worked_answer() {
    let held: Value =
        serde_json::from_str(include_str!("../test_vectors/concurrency/vectors.json"))
            .expect("the vectors read");
    assert_eq!(held["version"], 1);
    for one in held["vectors"].as_array().expect("a list") {
        let steps: Vec<Step> = one["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .map(|step| {
                let read = step[1].as_u64().expect("an edition");
                match step[0].as_str() {
                    Some("post") => Step::Post { read },
                    Some("close") => Step::Close { read },
                    other => panic!("unknown step {other:?}"),
                }
            })
            .collect();
        let expected: Vec<bool> = one["accepted"]
            .as_array()
            .expect("answers")
            .iter()
            .map(|v| v.as_bool().expect("yes or no"))
            .collect();
        assert_eq!(replay(4, &steps), expected, "{}", one["id"]);
    }
}

#[test]
fn two_racing_reversals_leave_one() {
    let mut reversed = BTreeMap::new();
    assert!(accept_reversal(&mut reversed, "e1", "r1").is_ok());
    assert!(accept_reversal(&mut reversed, "e1", "r2").is_err());
    assert_eq!(reversed.len(), 1);
}

//! Identities across the public face: an attempt id is not an operation id even when the two read the same, and reusing an operation id
//! with changed content is refused.

#![forbid(unsafe_code)]

use vimbai_ledger_core::concurrency_contracts::retry_equivalence::{is_retry, Attempt};

#[test]
fn an_attempt_id_never_stands_for_an_operation() {
    let first = Attempt {
        book: "b".into(),
        operation: "op-1".into(),
        content: "x".into(),
        attempt: "op-1".into(),
    };
    let second = Attempt {
        attempt: "a-2".into(),
        ..first.clone()
    };
    assert!(is_retry(&first, &second));
    let reused = Attempt {
        content: "y".into(),
        ..first.clone()
    };
    assert!(!is_retry(&first, &reused));
    assert_eq!(first.attempt, first.operation);
    assert!(!is_retry(
        &first,
        &Attempt {
            operation: "a-2".into(),
            ..first.clone()
        }
    ));
}

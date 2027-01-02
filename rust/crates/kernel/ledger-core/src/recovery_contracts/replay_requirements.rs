//! Replaying work after a failure: only work that was accepted, exactly as it was, in its own Book and under its original operation. A
//! replay that would give a new operation id, or change the content, is refused.

use crate::concurrency_contracts::retry_equivalence::{is_retry, Attempt};

pub fn may_replay(original: &Attempt, replay: &Attempt, accepted: bool) -> bool {
    accepted && is_retry(original, replay)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replay_under_a_new_operation_is_refused() {
        let first = Attempt {
            book: "b".into(),
            operation: "op".into(),
            content: "x".into(),
            attempt: "a1".into(),
        };
        assert!(may_replay(
            &first,
            &Attempt {
                attempt: "a2".into(),
                ..first.clone()
            },
            true
        ));
        assert!(!may_replay(
            &first,
            &Attempt {
                operation: "op-new".into(),
                ..first.clone()
            },
            true
        ));
        assert!(!may_replay(&first, &first.clone(), false));
    }
}

//! A retry is the same operation, in the same Book, with the same content. A new attempt id on it changes nothing: it is still one
//! effect. Other content under the same operation is not a retry.

use crate::security_contracts::replay_constraints::{classify_replay, Replay};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub book: String,
    pub operation: String,
    pub content: String,
    pub attempt: String,
}

pub fn is_retry(first: &Attempt, again: &Attempt) -> bool {
    first.book == again.book
        && classify_replay(
            Some((&first.operation, &first.content)),
            &again.operation,
            &again.content,
        ) == Replay::Retry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_attempt_id_on_the_same_request_is_still_a_retry() {
        let first = Attempt {
            book: "b".into(),
            operation: "op".into(),
            content: "x".into(),
            attempt: "a1".into(),
        };
        assert!(is_retry(
            &first,
            &Attempt {
                attempt: "a2".into(),
                ..first.clone()
            }
        ));
        assert!(!is_retry(
            &first,
            &Attempt {
                content: "y".into(),
                ..first.clone()
            }
        ));
        assert!(!is_retry(
            &first,
            &Attempt {
                book: "c".into(),
                ..first.clone()
            }
        ));
    }
}

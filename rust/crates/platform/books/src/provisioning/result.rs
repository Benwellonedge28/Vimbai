//! The result of setting a Book up: ready only when every planned step has a checkpoint; otherwise the steps left.

use super::checkpoints::{self, Checkpoint};
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ready,
    Incomplete { remaining: Vec<String> },
}

pub fn outcome(plan: &[&str], book: &BookId, made: &[Checkpoint]) -> Outcome {
    let remaining = checkpoints::remaining(plan, book, made);
    if remaining.is_empty() {
        Outcome::Ready
    } else {
        Outcome::Incomplete {
            remaining: remaining.into_iter().map(str::to_owned).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_only_when_every_step_landed() {
        let book = BookId::parse("b").unwrap();
        let one = Checkpoint {
            book: book.clone(),
            step: "a".into(),
            receipt: "r".into(),
        };
        assert_eq!(
            outcome(&["a"], &book, std::slice::from_ref(&one)),
            Outcome::Ready
        );
        assert_eq!(
            outcome(&["a", "b"], &book, &[one]),
            Outcome::Incomplete {
                remaining: vec!["b".into()]
            }
        );
    }
}

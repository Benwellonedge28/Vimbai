//! Creating a Book with its owner. Where the store can hold both in one transaction, they commit together; where it
//! cannot, each step is recorded as it lands and the Book is not active until both are durable: half of it is provisional.

use crate::foundation::state::OperationState;

/// How far a Book's creation has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub book_durable: bool,
    pub owner_durable: bool,
}

/// The state a Book takes for the progress recorded so far. Only both steps durable make it active, whether they
/// committed together or one after the other.
pub fn state(progress: Progress) -> OperationState {
    match (progress.book_durable, progress.owner_durable) {
        (true, true) => OperationState::Active,
        (true, false) | (false, true) => OperationState::Provisional,
        (false, false) => OperationState::Staged,
    }
}

/// The steps still to land, in order.
pub fn remaining(progress: Progress) -> Vec<&'static str> {
    let mut steps = Vec::new();
    if !progress.book_durable {
        steps.push("book");
    }
    if !progress.owner_durable {
        steps.push("owner");
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_without_its_owner_is_not_active() {
        let half = Progress {
            book_durable: true,
            owner_durable: false,
        };
        assert_eq!(state(half), OperationState::Provisional);
        assert_eq!(remaining(half), ["owner"]);
        assert_eq!(
            state(Progress {
                book_durable: true,
                owner_durable: true
            }),
            OperationState::Active
        );
        assert_eq!(state(Progress::default()), OperationState::Staged);
    }
}

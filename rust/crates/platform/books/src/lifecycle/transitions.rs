//! Which lifecycle moves are allowed. A move is checked against the revisions it was decided on and never has a
//! financial effect by itself.

use super::guards::{self, Revisions};
use super::states::LifecycleState::{self, *};
use crate::errors::BookError;

/// Whether `to` may follow `from`.
pub fn allowed(from: LifecycleState, to: LifecycleState) -> bool {
    matches!(
        (from, to),
        (Creating, Active)
            | (Active, Suspended)
            | (Suspended, Active)
            | (Active | Suspended, Closed)
            | (Closed, Active)
            | (Closed, Archived)
            | (Archived, Restored)
            | (Restored, Active)
            | (Closed | Archived, DisposalRequested)
            | (DisposalRequested, Disposed)
            | (DisposalRequested, Closed)
    )
}

/// One move, checked. What it returns is the new state; it posts, closes and deletes nothing.
pub fn transition(
    from: LifecycleState,
    to: LifecycleState,
    expected: Revisions,
    current: Revisions,
) -> Result<LifecycleState, BookError> {
    guards::check(expected, current)?;
    if !allowed(from, to) {
        return Err(BookError::Conflict(format!(
            "A {} Book cannot become {}.",
            from.code(),
            to.code().replace('_', " ")
        )));
    }
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_cannot_skip_to_disposed_or_be_revived_from_it() {
        let revisions = Revisions {
            book: 1,
            scope: 1,
            membership: 1,
        };
        assert_eq!(
            transition(Active, Closed, revisions, revisions).unwrap(),
            Closed
        );
        assert!(transition(Active, Disposed, revisions, revisions).is_err());
        for state in LifecycleState::ALL {
            assert!(!allowed(Disposed, state));
        }
        let moved = Revisions {
            book: 2,
            ..revisions
        };
        assert!(transition(Active, Closed, revisions, moved).is_err());
    }
}

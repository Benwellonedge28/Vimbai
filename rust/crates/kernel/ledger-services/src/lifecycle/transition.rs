//! A move applied: the preconditions checked, then the new state at the next revision.

use crate::lifecycle::preconditions::check;
use crate::lifecycle::state::State;
use crate::lifecycle::transition_result::Outcome;

pub fn apply(from: State, revision: u64, to: State, seen: u64, receipt: Option<&str>) -> Outcome {
    check(from, to, revision, seen, receipt).unwrap_or(Outcome::Applied {
        from,
        to,
        revision: revision + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posting_needs_a_receipt_and_a_stale_revision_is_refused() {
        assert!(matches!(
            apply(State::Approved, 3, State::Posted, 3, None),
            Outcome::Denied(_)
        ));
        assert_eq!(
            apply(State::Approved, 3, State::Posted, 3, Some("entry-9")),
            Outcome::Applied {
                from: State::Approved,
                to: State::Posted,
                revision: 4
            }
        );
        assert_eq!(
            apply(State::Approved, 3, State::Posted, 2, Some("entry-9")),
            Outcome::Stale { now: 3 }
        );
        assert!(matches!(
            apply(State::Posted, 4, State::Draft, 4, None),
            Outcome::Denied(_)
        ));
    }
}

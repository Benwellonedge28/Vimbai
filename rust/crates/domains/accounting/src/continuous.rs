//! Continuous accounting: work that runs as facts arrive rather than at month end. Scheduling, observing postings,
//! snapshot coverage and read projections are kept apart, and an open period never blocks a provisional view. Every
//! answer shows the source cut and policy revision it was computed at; anything that would produce a journal returns a
//! typed intent or the verified original, never a posting of its own.

pub mod commit_observer;
pub mod completeness;
pub mod consistency;
pub mod coordinator;
pub mod dependency_resolution;
pub mod pending_obligations;
pub mod processing_status;
pub mod projections;
pub mod revision;
pub mod schedules;
pub mod transaction_lifecycle;

/// The revisions a computation was made at.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revisions {
    pub book: String,
    pub fact: u64,
    pub policy: u64,
    pub ledger_cut: u64,
}

impl Revisions {
    pub fn new(book: &str, fact: u64, policy: u64, ledger_cut: u64) -> Revisions {
        Revisions {
            book: book.into(),
            fact,
            policy,
            ledger_cut,
        }
    }
}

/// A value with the cut it was computed at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamped<T> {
    pub value: T,
    pub at: Revisions,
    pub provisional: bool,
}

/// A provisional view is always available for an open period; it is marked as such.
pub fn provisional_view<T>(value: T, at: Revisions, period_open: bool) -> Stamped<T> {
    Stamped {
        value,
        at,
        provisional: period_open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_period_gives_a_provisional_view() {
        let view = provisional_view(2, Revisions::new("book-b", 1, 1, 1), true);
        assert!(view.provisional);
        assert_eq!(view.at.policy, 1);
    }
}

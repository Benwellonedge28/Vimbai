//! Closing a Book. New operations stop. Accounting periods stay as they were and the ledger keeps every entry; closing
//! a Book is not closing its books.

use super::states::LifecycleState;

/// What closing a Book does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Closure {
    pub stops_new_operations: bool,
    pub closes_periods: bool,
    pub deletes_history: bool,
}

pub fn close() -> (LifecycleState, Closure) {
    (
        LifecycleState::Closed,
        Closure {
            stops_new_operations: true,
            closes_periods: false,
            deletes_history: false,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_a_book_leaves_periods_and_history_alone() {
        let (state, closure) = close();
        assert!(!state.allows().write);
        assert!(state.allows().read);
        assert!(!closure.closes_periods && !closure.deletes_history);
    }
}

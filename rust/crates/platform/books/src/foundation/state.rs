//! How far an operation on a Book has got. Only an active result is ready; a cache write or a successful answer on the
//! wire says only that something was staged or sent.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OperationState {
    /// Prepared, not yet sent anywhere durable.
    Staged,
    /// Written where it can be lost, or accepted but not yet confirmed.
    Provisional,
    /// Written durably, not yet in effect.
    Durable,
    /// In effect.
    Active,
    /// Kept for reading, with no writes.
    ReadOnly,
}

impl OperationState {
    /// Whether the operation is ready to be relied on.
    pub fn ready(self) -> bool {
        self == OperationState::Active
    }

    /// Whether the Book may be written in this state.
    pub fn writable(self) -> bool {
        matches!(self, OperationState::Active)
    }
}

/// What the state is after a report of success from somewhere: a client's cache or an HTTP answer proves a send, not a
/// commit, so they never lift an operation past provisional on their own.
pub fn after_reported_success(current: OperationState, durable_receipt: bool) -> OperationState {
    match (current, durable_receipt) {
        (OperationState::ReadOnly, _) => OperationState::ReadOnly,
        (_, true) => OperationState::Durable.max(current),
        (OperationState::Staged, false) => OperationState::Provisional,
        (other, false) => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reported_success_without_a_receipt_is_provisional_and_only_active_is_ready() {
        assert_eq!(
            after_reported_success(OperationState::Staged, false),
            OperationState::Provisional
        );
        assert_eq!(
            after_reported_success(OperationState::Staged, true),
            OperationState::Durable
        );
        assert_eq!(
            after_reported_success(OperationState::ReadOnly, true),
            OperationState::ReadOnly
        );
        assert!(!OperationState::Durable.ready());
        assert!(OperationState::Active.ready());
        assert!(!OperationState::ReadOnly.writable());
    }
}

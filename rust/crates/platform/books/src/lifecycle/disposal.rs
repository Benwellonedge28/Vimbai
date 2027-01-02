//! Disposing of a Book. A request is only intent: nothing is removed until the lifecycle owner confirms, and a
//! request that is withdrawn leaves the Book closed with everything in it.

use super::states::LifecycleState;
use crate::errors::BookError;

/// What the lifecycle owner said about a disposal request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Pending,
    Confirmed { by: String },
    Withdrawn,
}

pub fn request(from: LifecycleState) -> Result<LifecycleState, BookError> {
    match from {
        LifecycleState::Closed | LifecycleState::Archived => Ok(LifecycleState::DisposalRequested),
        other => Err(BookError::Conflict(format!(
            "A {} Book is closed before it can be disposed of.",
            other.code()
        ))),
    }
}

/// The state after the owner's decision. Records are removed only in the Disposed state.
pub fn decide(decision: &Decision) -> LifecycleState {
    match decision {
        Decision::Pending => LifecycleState::DisposalRequested,
        Decision::Confirmed { .. } => LifecycleState::Disposed,
        Decision::Withdrawn => LifecycleState::Closed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_removes_nothing_until_confirmed() {
        assert_eq!(
            request(LifecycleState::Closed).unwrap(),
            LifecycleState::DisposalRequested
        );
        assert!(request(LifecycleState::Active).is_err());
        assert!(decide(&Decision::Pending).allows().read);
        assert_eq!(decide(&Decision::Withdrawn), LifecycleState::Closed);
        assert_eq!(
            decide(&Decision::Confirmed { by: "owner".into() }),
            LifecycleState::Disposed
        );
    }
}

//! Suspending a Book. New protected changes are held; durable transactions already recorded, and metadata the person
//! was not allowed to touch, stay exactly as they are.

use super::states::LifecycleState;

/// Whether a change may go ahead in a suspended Book: only reads.
pub fn permits(state: LifecycleState, protected_change: bool) -> bool {
    state != LifecycleState::Suspended || !protected_change
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suspension_holds_new_changes_only() {
        assert!(!permits(LifecycleState::Suspended, true));
        assert!(permits(LifecycleState::Suspended, false));
        assert!(permits(LifecycleState::Active, true));
    }
}

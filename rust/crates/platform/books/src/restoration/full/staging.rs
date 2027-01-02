//! Staging a full restore in its own generation, read-only. The Book's old rights are not carried in as active.

use crate::lifecycle::states::LifecycleState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub generation: u64,
    pub state: LifecycleState,
    pub active_rights: Vec<String>,
}

pub fn stage(live_generation: u64) -> Staged {
    Staged {
        generation: live_generation + 1,
        state: LifecycleState::Restored,
        active_rights: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_staged_restore_is_isolated_and_read_only() {
        let staged = stage(4);
        assert_eq!(staged.generation, 5);
        assert!(!staged.state.allows().write);
        assert!(staged.active_rights.is_empty());
    }
}

//! The shared outcome: all committed, all refused, or partly known. One side committed and another unknown is partly known.

use crate::distributed_verification::cross_ledger::participant_outcome::SideOutcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shared {
    AllCommitted,
    AllRefused,
    PartlyKnown,
}

pub fn of(sides: &[SideOutcome]) -> Shared {
    if !sides.is_empty() && sides.iter().all(|side| *side == SideOutcome::Committed) {
        Shared::AllCommitted
    } else if !sides.is_empty() && sides.iter().all(|side| *side == SideOutcome::Refused) {
        Shared::AllRefused
    } else {
        Shared::PartlyKnown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_side_committed_and_one_unknown_is_partly_known() {
        assert_eq!(
            of(&[SideOutcome::Committed, SideOutcome::Unknown]),
            Shared::PartlyKnown
        );
        assert_eq!(
            of(&[SideOutcome::Committed, SideOutcome::Committed]),
            Shared::AllCommitted
        );
    }
}

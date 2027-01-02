//! Restoring a Book from a copy. It comes back read-only. Its records, description, owner and scope are each checked
//! against current evidence, and only when all four pass may writes be routed to it.

use super::states::LifecycleState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Verified {
    pub records: bool,
    pub descriptor: bool,
    pub owner: bool,
    pub scope: bool,
}

impl Verified {
    pub fn all(self) -> bool {
        self.records && self.descriptor && self.owner && self.scope
    }
}

/// The state a restored Book is in: still Restored until every check passes and someone with current authority
/// activates it.
pub fn state(verified: Verified, authorised_now: bool) -> LifecycleState {
    if verified.all() && authorised_now {
        LifecycleState::Active
    } else {
        LifecycleState::Restored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restore_stays_read_only_until_every_check_passes() {
        let most = Verified {
            records: true,
            descriptor: true,
            owner: true,
            scope: false,
        };
        assert_eq!(state(most, true), LifecycleState::Restored);
        assert_eq!(
            state(
                Verified {
                    scope: true,
                    ..most
                },
                false
            ),
            LifecycleState::Restored
        );
        assert_eq!(
            state(
                Verified {
                    scope: true,
                    ..most
                },
                true
            ),
            LifecycleState::Active
        );
    }
}

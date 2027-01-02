//! The policy as read for a posting: its reference and the edition read. If the policy changed before the commit, the commit is
//! refused rather than posting under a policy nobody checked.

use crate::accounting_constraints::policy_reference::PolicyRef;
use crate::concurrency_contracts::state_version::expect_current;
use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicySnapshot {
    pub policy: PolicyRef,
    pub read_at: StateEdition,
}

impl PolicySnapshot {
    pub fn still_current(&self, now: StateEdition) -> Result<(), LedgerError> {
        expect_current(self.read_at, now).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_policy_changed_after_it_was_read_refuses_the_commit() {
        let read = PolicySnapshot {
            policy: PolicyRef::new("revenue", 2).unwrap(),
            read_at: StateEdition(5),
        };
        assert!(read.still_current(StateEdition(5)).is_ok());
        assert!(read.still_current(StateEdition(6)).is_err());
    }
}

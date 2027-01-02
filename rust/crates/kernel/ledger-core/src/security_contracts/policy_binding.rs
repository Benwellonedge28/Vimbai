//! The business policy an entry was decided under is kept apart from the access decision that let someone post it. An old policy edition
//! grants no access today, and an access decision says nothing about the accounting.

use crate::accounting_constraints::policy_reference::PolicyRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyBinding {
    pub business_policy: PolicyRef,
    /// Security's reference for the access decision, opaque to the kernel.
    pub access_decision: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_business_policy_and_the_access_decision_are_two_facts() {
        let binding = PolicyBinding {
            business_policy: PolicyRef::new("revenue", 2).unwrap(),
            access_decision: "ad-9".into(),
        };
        assert_eq!(binding.business_policy.edition.0, 2);
        assert_eq!(binding.access_decision, "ad-9");
    }
}

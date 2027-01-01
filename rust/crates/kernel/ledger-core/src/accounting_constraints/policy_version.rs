//! An entry is verified against the policy edition it was decided under, even after a newer one is in force. A newer edition never
//! re-judges past entries.

use crate::accounting_constraints::policy_reference::PolicyRef;

/// The edition to verify an entry by: the one it recorded.
pub fn edition_for_verifying<'a>(recorded: &'a PolicyRef, _current: &PolicyRef) -> &'a PolicyRef {
    recorded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_past_entry_is_judged_by_the_edition_it_was_decided_under() {
        let then = PolicyRef::new("revenue", 1).unwrap();
        let now = PolicyRef::new("revenue", 3).unwrap();
        assert_eq!(edition_for_verifying(&then, &now).edition.0, 1);
    }
}

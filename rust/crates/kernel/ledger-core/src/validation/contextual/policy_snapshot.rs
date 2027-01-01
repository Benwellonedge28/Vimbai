//! The policy a validation used, at its edition and for its Book. No policy means no policy: the current default is never assumed.

use crate::accounting_constraints::policy_snapshot::PolicySnapshot;
use crate::foundation::errors::LedgerError;

pub fn policy_given(snapshot: Option<&PolicySnapshot>) -> Result<&PolicySnapshot, LedgerError> {
    snapshot.ok_or(LedgerError::Unreadable {
        what: "the policy this entry was checked against",
        said: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_policy_given_none_is_assumed() {
        assert!(policy_given(None).is_err());
    }
}

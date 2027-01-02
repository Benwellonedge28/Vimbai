//! A reference to the accounting policy an entry was decided under: its name and edition. A reference says which policy was claimed; it
//! is not evidence the policy allowed the entry, and the kernel never treats it as such.

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::PolicyEdition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyRef {
    pub policy: String,
    pub edition: PolicyEdition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyStanding {
    /// Only named; nothing checked it.
    Claimed,
    /// Its owner checked the entry against it.
    Verified,
}

impl PolicyRef {
    pub fn new(policy: &str, edition: u32) -> Result<Self, LedgerError> {
        if policy.trim().is_empty() {
            return Err(LedgerError::Unreadable {
                what: "a policy name",
                said: String::new(),
            });
        }
        Ok(Self {
            policy: policy.to_owned(),
            edition: PolicyEdition(edition),
        })
    }

    /// What a reference alone establishes.
    pub fn standing(&self) -> PolicyStanding {
        PolicyStanding::Claimed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naming_a_policy_does_not_make_it_verified() {
        let one = PolicyRef::new("revenue-recognition", 3).unwrap();
        assert_eq!(one.standing(), PolicyStanding::Claimed);
        assert!(PolicyRef::new(" ", 1).is_err());
    }
}

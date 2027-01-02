//! A reference to a membership as Tenancy holds it: whose, in which scope, valid until when, at which version. What it
//! allows comes from Tenancy or from the Book's own independent relation, never from the reference itself.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembershipReference {
    pub user: String,
    pub scope: String,
    pub version: u32,
    /// ISO date after which the reference no longer holds.
    pub valid_until: Option<String>,
}

/// Whether the reference can still be used on `today` at the version Tenancy now has.
pub fn current(reference: &MembershipReference, today: &str, tenancy_version: u32) -> bool {
    reference.version == tenancy_version
        && reference
            .valid_until
            .as_deref()
            .is_none_or(|until| today <= until)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_version_or_lapsed_reference_is_not_current() {
        let reference = MembershipReference {
            user: "u".into(),
            scope: "coop".into(),
            version: 4,
            valid_until: Some("2027-03-31".into()),
        };
        assert!(current(&reference, "2027-01-02", 4));
        assert!(!current(&reference, "2027-01-02", 5));
        assert!(!current(&reference, "2027-04-01", 4));
    }
}

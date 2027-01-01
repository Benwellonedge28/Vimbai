//! Which ways of finding an account a Book allows, as Accounting sets them. A Book whose chart carries roles answers purposes by
//! role; an older Book is allowed its names as well, and only while it has accounts with no role.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolutionPolicy {
    pub explicit: bool,
    pub by_role: bool,
    /// Reading a roleless chart by name, for a Book opened before roles existed.
    pub legacy_names: bool,
}

impl Default for ResolutionPolicy {
    fn default() -> Self {
        Self {
            explicit: true,
            by_role: true,
            legacy_names: true,
        }
    }
}

impl ResolutionPolicy {
    /// The policy for a Book whose chart has no roleless account: names are never consulted.
    pub fn roles_only() -> Self {
        Self {
            legacy_names: false,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roles_only_book_never_reads_names() {
        assert!(!ResolutionPolicy::roles_only().legacy_names);
        assert!(ResolutionPolicy::default().legacy_names);
    }
}

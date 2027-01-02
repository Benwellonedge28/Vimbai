//! A capability as defined: its id and version, whether its owner supports it, and which profiles product policy offers
//! it to. None of these is authority to use it; that is asked separately, of the person's current role.

use crate::foundation::book_type::BookTypeId;

/// A capability's stable id and version. Neither changes with the label a Book shows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CapabilityId {
    pub name: String,
    pub version: u32,
}

impl CapabilityId {
    pub fn new(name: &str, version: u32) -> Self {
        CapabilityId {
            name: name.to_owned(),
            version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub id: CapabilityId,
    /// The owning service says it supports this capability.
    pub owner_supports: bool,
    /// The profiles product policy offers it to.
    pub offered_to: Vec<BookTypeId>,
    /// Owners it needs to reach to work.
    pub depends_on: Vec<String>,
    /// Whether a plan has to include it.
    pub paid: bool,
}

impl Definition {
    /// Whether policy offers it to a profile. Says nothing about support or authority.
    pub fn offered(&self, profile: BookTypeId) -> bool {
        self.offered_to.contains(&profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn being_offered_is_not_being_supported() {
        let definition = Definition {
            id: CapabilityId::new("payroll", 1),
            owner_supports: false,
            offered_to: vec![BookTypeId::Company],
            depends_on: vec![],
            paid: true,
        };
        assert!(definition.offered(BookTypeId::Company));
        assert!(!definition.owner_supports);
        assert!(!definition.offered(BookTypeId::Household));
    }
}

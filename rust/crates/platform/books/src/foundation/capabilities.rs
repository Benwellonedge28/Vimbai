//! A capability as the foundation declares it: a name and whether a launch Book may have it. The declaration favours no
//! profile; which Books actually get a capability is the capability engine's answer, from data.

use super::book_type::BookTypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityDeclaration {
    pub name: String,
    /// The profiles the capability may be offered to. A new declaration is open to all six.
    pub offered_to: Vec<BookTypeId>,
}

impl CapabilityDeclaration {
    pub fn new(name: &str) -> Self {
        CapabilityDeclaration {
            name: name.to_owned(),
            offered_to: BookTypeId::ALL.to_vec(),
        }
    }

    pub fn may_be_offered_to(&self, profile: BookTypeId) -> bool {
        self.offered_to.contains(&profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_declaration_is_neutral_across_the_launch_books() {
        let invoices = CapabilityDeclaration::new("invoices");
        assert!(BookTypeId::ALL
            .iter()
            .all(|one| invoices.may_be_offered_to(*one)));
    }
}

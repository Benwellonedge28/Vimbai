//! The capabilities this engine knows, by versioned id. A Book's profile label changes nothing about a capability's id;
//! a newer version is a new entry beside the old one.

use std::collections::BTreeMap;

use super::definition::{CapabilityId, Definition};
use crate::errors::BookError;

#[derive(Clone, Debug, Default)]
pub struct CapabilityRegistry {
    entries: BTreeMap<CapabilityId, Definition>,
}

impl CapabilityRegistry {
    /// Register a definition. An id already registered is never redefined.
    pub fn register(&mut self, definition: Definition) -> Result<(), BookError> {
        if self.entries.contains_key(&definition.id) {
            return Err(BookError::Conflict(format!(
                "Capability {} version {} is already defined; a change is a new version.",
                definition.id.name, definition.id.version
            )));
        }
        self.entries.insert(definition.id.clone(), definition);
        Ok(())
    }

    pub fn get(&self, id: &CapabilityId) -> Option<&Definition> {
        self.entries.get(id)
    }

    /// The newest version of a capability by name.
    pub fn latest(&self, name: &str) -> Option<&Definition> {
        self.entries
            .values()
            .filter(|one| one.id.name == name)
            .max_by_key(|one| one.id.version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;

    fn definition(version: u32) -> Definition {
        Definition {
            id: CapabilityId::new("invoices", version),
            owner_supports: true,
            offered_to: BookTypeId::ALL.to_vec(),
            depends_on: vec![],
            paid: false,
        }
    }

    #[test]
    fn a_change_is_a_new_version_beside_the_old() {
        let mut registry = CapabilityRegistry::default();
        registry.register(definition(1)).unwrap();
        assert!(registry.register(definition(1)).is_err());
        registry.register(definition(2)).unwrap();
        assert_eq!(registry.latest("invoices").unwrap().id.version, 2);
        assert!(registry.get(&CapabilityId::new("invoices", 1)).is_some());
    }
}

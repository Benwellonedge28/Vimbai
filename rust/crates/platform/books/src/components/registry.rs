//! The components this engine has. Being registered says the engine can run a component; it is not evidence that the
//! component's data is in any Book or archive.

use std::collections::BTreeMap;

use super::descriptor::ComponentDescriptor;
use crate::errors::BookError;

#[derive(Clone, Debug, Default)]
pub struct ComponentRegistry {
    components: BTreeMap<String, ComponentDescriptor>,
}

impl ComponentRegistry {
    pub fn register(&mut self, descriptor: ComponentDescriptor) -> Result<(), BookError> {
        if self.components.contains_key(&descriptor.id) {
            return Err(BookError::Conflict(format!(
                "Component {} is already registered.",
                descriptor.id
            )));
        }
        self.components.insert(descriptor.id.clone(), descriptor);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&ComponentDescriptor> {
        self.components.get(id)
    }

    /// Whether an archive holds a component's data: answered from the archive's own parts, never from the registry.
    pub fn archive_holds(&self, _id: &str, archive_parts: &[String], part: &str) -> bool {
        archive_parts.iter().any(|held| held == part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::descriptor::ledger;

    #[test]
    fn registered_is_not_present_in_an_archive() {
        let mut registry = ComponentRegistry::default();
        registry.register(ledger()).unwrap();
        assert!(registry.register(ledger()).is_err());
        assert!(registry.get("ledger").is_some());
        assert!(!registry.archive_holds("ledger", &["manifest".into()], "ledger"));
    }
}

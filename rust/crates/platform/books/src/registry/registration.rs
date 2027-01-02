//! Registering a profile: its id is fixed once registered and its contract is versioned. Registering does not switch the
//! profile on anywhere; that is each deployment's own decision.

use std::collections::BTreeMap;

use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;

/// A profile's registered contract: the editions it has had, oldest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registered {
    pub profile: BookTypeId,
    pub editions: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    registered: BTreeMap<BookTypeId, Registered>,
}

impl Registry {
    /// The registry with the six launch profiles at their current editions.
    pub fn launch() -> Self {
        let mut registry = Registry::default();
        for definition in crate::types::definition::all() {
            registry
                .register(definition.profile, definition.edition)
                .expect("each launch profile is registered once");
        }
        registry
    }

    /// Register a profile's first edition, or a newer edition of one already registered.
    pub fn register(&mut self, profile: BookTypeId, edition: u32) -> Result<(), BookError> {
        let entry = self
            .registered
            .entry(profile)
            .or_insert_with(|| Registered {
                profile,
                editions: Vec::new(),
            });
        if entry.editions.last().is_some_and(|last| *last >= edition) || edition == 0 {
            return Err(BookError::Conflict(format!(
                "{profile} already has edition {edition} or a newer one; editions only move forward."
            )));
        }
        entry.editions.push(edition);
        Ok(())
    }

    pub fn get(&self, profile: BookTypeId) -> Option<&Registered> {
        self.registered.get(&profile)
    }

    pub fn profiles(&self) -> impl Iterator<Item = BookTypeId> + '_ {
        self.registered.keys().copied()
    }

    /// Whether a profile's edition was ever registered.
    pub fn has_edition(&self, profile: BookTypeId, edition: u32) -> bool {
        self.get(profile)
            .is_some_and(|one| one.editions.contains(&edition))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_launch_profile_is_registered_and_editions_only_move_forward() {
        let mut registry = Registry::launch();
        assert_eq!(registry.profiles().count(), 6);
        assert!(registry.register(BookTypeId::Hustle, 1).is_err());
        registry.register(BookTypeId::Hustle, 2).unwrap();
        assert!(registry.has_edition(BookTypeId::Hustle, 1));
        assert!(registry.has_edition(BookTypeId::Hustle, 2));
    }
}

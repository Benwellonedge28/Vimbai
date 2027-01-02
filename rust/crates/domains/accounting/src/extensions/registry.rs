//! The provider registry: each provider is registered at an approved revision for the scopes it may serve. Two active
//! providers for the same purpose in the same scope are refused unless one has been explicitly selected.

use std::collections::BTreeMap;

use super::ProviderRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    pub reference: ProviderRef,
    pub scopes: Vec<String>,
    pub approved: bool,
}

#[derive(Default)]
pub struct ProviderRegistry {
    active: Vec<Registration>,
    selected: BTreeMap<(String, String), String>,
}

impl ProviderRegistry {
    pub fn register(&mut self, registration: Registration) -> Result<(), String> {
        if !registration.approved {
            return Err(format!(
                "{} revision {} has not been approved.",
                registration.reference.provider, registration.reference.revision
            ));
        }
        for held in &self.active {
            let overlap = held.reference.purpose == registration.reference.purpose
                && held.reference.provider != registration.reference.provider
                && held
                    .scopes
                    .iter()
                    .any(|scope| registration.scopes.contains(scope));
            if overlap {
                let explicit = registration.scopes.iter().all(|scope| {
                    self.selected
                        .contains_key(&(registration.reference.purpose.clone(), scope.clone()))
                });
                if !explicit {
                    return Err(format!(
                        "{} already serves {} here; choose one explicitly.",
                        held.reference.provider, held.reference.purpose
                    ));
                }
            }
        }
        self.active.retain(|held| {
            held.reference.provider != registration.reference.provider
                || held.reference.purpose != registration.reference.purpose
        });
        self.active.push(registration);
        Ok(())
    }

    pub fn select(&mut self, purpose: &str, scope: &str, provider: &str) {
        self.selected
            .insert((purpose.to_owned(), scope.to_owned()), provider.to_owned());
    }

    /// The one provider serving a purpose in a scope, or why there is not exactly one.
    pub fn provider_for(&self, purpose: &str, scope: &str) -> Result<&Registration, String> {
        let candidates: Vec<&Registration> = self
            .active
            .iter()
            .filter(|held| {
                held.reference.purpose == purpose
                    && held.scopes.iter().any(|held_scope| held_scope == scope)
            })
            .collect();
        if let Some(chosen) = self.selected.get(&(purpose.to_owned(), scope.to_owned())) {
            return candidates
                .into_iter()
                .find(|held| &held.reference.provider == chosen)
                .ok_or_else(|| format!("{chosen} is selected but not registered."));
        }
        match candidates.as_slice() {
            [one] => Ok(one),
            [] => Err(format!("No provider serves {purpose} in {scope}.")),
            _ => Err(format!(
                "More than one provider serves {purpose} in {scope}."
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registration(provider: &str) -> Registration {
        Registration {
            reference: ProviderRef {
                provider: provider.into(),
                revision: "r1".into(),
                purpose: "framework".into(),
            },
            scopes: vec!["book-b".into()],
            approved: true,
        }
    }

    #[test]
    fn two_owners_of_one_purpose_need_a_choice() {
        let mut registry = ProviderRegistry::default();
        registry.register(registration("a")).unwrap();
        assert!(registry.register(registration("b")).is_err());
        registry.select("framework", "book-b", "b");
        registry.register(registration("b")).unwrap();
        assert_eq!(
            registry
                .provider_for("framework", "book-b")
                .unwrap()
                .reference
                .provider,
            "b"
        );
        assert!(registry
            .register(Registration {
                approved: false,
                ..registration("c")
            })
            .is_err());
    }
}

//! Putting a register together, and refusing one that contradicts itself.

use std::collections::BTreeMap;

use super::{snapshots::digest_of, CurrencyRegistry};
use crate::definition::CurrencyDefinition;
use crate::redenomination::Redenomination;
use crate::CurrencyError;

/// Collects definitions. Nothing can be looked up until [`build`](Self::build) has checked all of them together.
#[derive(Clone, Debug, Default)]
pub struct RegistryBuilder {
    definitions: Vec<CurrencyDefinition>,
    changes: Vec<Redenomination>,
}

impl RegistryBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Everything `registry` holds, to add to. `registry` itself does not change.
    pub fn from_registry(registry: &CurrencyRegistry) -> Self {
        Self {
            definitions: registry.definitions().to_vec(),
            changes: registry.redenominations().to_vec(),
        }
    }

    #[must_use]
    pub fn currency(mut self, definition: CurrencyDefinition) -> Self {
        self.definitions.push(definition);
        self
    }

    #[must_use]
    pub fn change(mut self, change: Redenomination) -> Self {
        self.changes.push(change);
        self
    }

    /// Refuses two definitions of one currency, two currencies of one namespace with the same code on the same day, and a change
    /// that names a currency which is not here.
    pub fn build(self) -> Result<CurrencyRegistry, CurrencyError> {
        let Self {
            mut definitions,
            mut changes,
        } = self;
        definitions.sort_by(|one, other| one.id.cmp(&other.id));
        changes.sort_by(|one, other| {
            (one.from(), one.effective()).cmp(&(other.from(), other.effective()))
        });

        let mut by_id = BTreeMap::new();
        let mut by_code: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (at, one) in definitions.iter().enumerate() {
            one.check()?;
            if by_id.insert(one.currency().clone(), at).is_some() {
                return Err(CurrencyError::IdentifierCollision(one.id.to_string()));
            }
            let same_code = by_code.entry(one.code.clone()).or_default();
            let clashes = same_code.iter().any(|&other| {
                let other: &CurrencyDefinition = &definitions[other];
                other.currency().namespace() == one.currency().namespace()
                    && other.period.overlaps(one.period)
            });
            if clashes {
                return Err(CurrencyError::IdentifierCollision(one.code.to_string()));
            }
            same_code.push(at);
        }
        for pair in changes.windows(2) {
            if pair[0].from() == pair[1].from() {
                return Err(CurrencyError::InvalidRedenomination(
                    pair[0].from().to_string(),
                ));
            }
        }
        for change in &changes {
            for id in [change.from(), change.to()] {
                if !by_id.contains_key(id) {
                    return Err(CurrencyError::UnknownCurrency(id.to_string()));
                }
            }
        }
        let snapshot = digest_of(&definitions, &changes);
        Ok(CurrencyRegistry {
            definitions,
            changes,
            by_id,
            by_code,
            snapshot,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom::custom_currency;
    use crate::registry::bundled;

    #[test]
    fn one_identity_cannot_be_defined_twice() {
        let token = custom_currency("LETS", "Village hours", 2).expect("a currency");
        let twice = RegistryBuilder::new()
            .currency(token.clone())
            .currency(token);
        assert!(matches!(
            twice.build(),
            Err(CurrencyError::IdentifierCollision(_))
        ));
    }

    #[test]
    fn the_order_of_adding_does_not_change_the_register() {
        let one = custom_currency("ONE", "One", 0).expect("a currency");
        let two = custom_currency("TWO", "Two", 2).expect("a currency");
        let build = |list: [&CurrencyDefinition; 2]| {
            let builder = RegistryBuilder::new();
            let builder = list.into_iter().fold(builder, |b, c| b.currency(c.clone()));
            builder.build().expect("a register")
        };
        assert_eq!(
            build([&one, &two]).snapshot_id(),
            build([&two, &one]).snapshot_id()
        );
        let mut changed = two.clone();
        changed.minor_units = crate::precision::MinorUnits::Decimal(3);
        assert_ne!(
            build([&one, &two]).snapshot_id(),
            build([&one, &changed]).snapshot_id()
        );
    }

    #[test]
    fn a_change_to_a_currency_nobody_defined_is_refused() {
        let known = &bundled().redenominations()[0];
        let lonely = RegistryBuilder::new().change(known.clone());
        assert!(matches!(
            lonely.build(),
            Err(CurrencyError::UnknownCurrency(_))
        ));
        // and one currency is changed into another once
        let twice = RegistryBuilder::from_registry(bundled()).change(known.clone());
        assert!(matches!(
            twice.build(),
            Err(CurrencyError::InvalidRedenomination(_))
        ));
    }
}

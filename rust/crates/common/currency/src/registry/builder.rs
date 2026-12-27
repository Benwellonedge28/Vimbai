//! Putting a register together, and refusing one that contradicts itself.

use std::collections::BTreeMap;

use vimbai_common::temporal::CivilDate;

use super::{snapshots::digest_of, CurrencyRegistry};
use crate::definition::CurrencyDefinition;
use crate::identity::CurrencyId;
use crate::issuing_authorities::Issuance;
use crate::jurisdiction::{CurrencyUsage, JurisdictionReference, UsageRole};
use crate::monetary_unions::MonetaryUnion;
use crate::redenomination::Redenomination;
use crate::CurrencyError;

/// Collects definitions. Nothing can be looked up until [`build`](Self::build) has checked all of them together.
#[derive(Clone, Debug, Default)]
pub struct RegistryBuilder {
    definitions: Vec<CurrencyDefinition>,
    changes: Vec<Redenomination>,
    usages: Vec<CurrencyUsage>,
    unions: Vec<MonetaryUnion>,
    issuances: Vec<Issuance>,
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
            usages: registry.own_usages().to_vec(),
            unions: registry.unions().to_vec(),
            issuances: registry.issuances().to_vec(),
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

    #[must_use]
    pub fn usage(mut self, usage: CurrencyUsage) -> Self {
        self.usages.push(usage);
        self
    }

    #[must_use]
    pub fn union(mut self, union: MonetaryUnion) -> Self {
        self.unions.push(union);
        self
    }

    #[must_use]
    pub fn issuance(mut self, issuance: Issuance) -> Self {
        self.issuances.push(issuance);
        self
    }

    /// Refuses two definitions of one currency, two currencies of one namespace with the same code on the same day, a use told
    /// twice for the same day, and a change, use, union or issuer that names a currency which is not here.
    pub fn build(self) -> Result<CurrencyRegistry, CurrencyError> {
        let Self {
            mut definitions,
            mut changes,
            mut usages,
            mut unions,
            mut issuances,
        } = self;
        definitions.sort_by(|one, other| one.id.cmp(&other.id));
        changes.sort_by(|one, other| {
            (one.from(), one.effective()).cmp(&(other.from(), other.effective()))
        });

        usages.sort_by(|one, other| usage_order(one).cmp(&usage_order(other)));
        unions.sort_by(|one, other| {
            (one.currency(), one.name()).cmp(&(other.currency(), other.name()))
        });
        issuances.sort_by(|one, other| {
            (&one.currency, one.authority.name()).cmp(&(&other.currency, other.authority.name()))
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
        for pair in usages.windows(2) {
            let same = usage_key(&pair[0]) == usage_key(&pair[1]);
            if same && pair[0].period.overlaps(pair[1].period) {
                return Err(CurrencyError::InvalidDefinition(format!(
                    "the use of {} in {}",
                    pair[0].currency, pair[0].place
                )));
            }
        }
        let named = changes
            .iter()
            .flat_map(|change| [change.from(), change.to()])
            .chain(usages.iter().map(|one| &one.currency))
            .chain(unions.iter().map(MonetaryUnion::currency))
            .chain(issuances.iter().map(|one| &one.currency));
        for id in named {
            if !by_id.contains_key(id) {
                return Err(CurrencyError::UnknownCurrency(id.to_string()));
            }
        }
        let snapshot = digest_of(&definitions, &changes, &usages, &unions, &issuances);
        Ok(CurrencyRegistry {
            definitions,
            changes,
            usages,
            unions,
            issuances,
            by_id,
            by_code,
            snapshot,
        })
    }
}

fn usage_key(one: &CurrencyUsage) -> (JurisdictionReference, &CurrencyId, UsageRole) {
    (one.place, &one.currency, one.role)
}

fn usage_order(
    one: &CurrencyUsage,
) -> (
    (JurisdictionReference, &CurrencyId, UsageRole),
    Option<CivilDate>,
) {
    (usage_key(one), one.period.first())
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

    #[test]
    fn a_use_told_twice_or_of_an_unknown_currency_is_refused() {
        let one = bundled().own_usages()[0].clone();
        let twice = RegistryBuilder::from_registry(bundled()).usage(one.clone());
        assert!(matches!(
            twice.build(),
            Err(CurrencyError::InvalidDefinition(_))
        ));
        let lonely = RegistryBuilder::new().usage(one);
        assert!(matches!(
            lonely.build(),
            Err(CurrencyError::UnknownCurrency(_))
        ));
        // and a register that knows less about the world is another register
        let copy = RegistryBuilder::from_registry(bundled()).build();
        assert_eq!(
            copy.expect("a register").snapshot_id(),
            bundled().snapshot_id()
        );
        let mut less = RegistryBuilder::from_registry(bundled());
        less.issuances.pop();
        let less = less.build().expect("a register");
        assert_ne!(less.snapshot_id(), bundled().snapshot_id());
    }
}

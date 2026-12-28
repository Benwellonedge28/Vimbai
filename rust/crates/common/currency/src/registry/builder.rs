//! Putting a register together, and refusing one that contradicts itself.

use std::collections::BTreeMap;

use vimbai_common::temporal::CivilDate;

use super::{snapshots::digest_of, CurrencyRegistry, RegistrySnapshotId};
use crate::definition::CurrencyDefinition;
use crate::denomination::Denomination;
use crate::digital::DigitalForm;
use crate::identity::CurrencyId;
use crate::issuing_authorities::Issuance;
use crate::jurisdiction::{CurrencyUsage, JurisdictionReference, UsageRole};
use crate::localisation::{AlternativeName, CurrencySymbol, LocalisedName};
use crate::monetary_unions::MonetaryUnion;
use crate::precision::CashIncrement;
use crate::redenomination::{RedemptionTerms, Redenomination};
use crate::CurrencyError;

/// Collects definitions. Nothing can be looked up until [`build`](Self::build) has checked all of them together.
#[derive(Clone, Debug, Default)]
pub struct RegistryBuilder {
    definitions: Vec<CurrencyDefinition>,
    changes: Vec<Redenomination>,
    usages: Vec<CurrencyUsage>,
    unions: Vec<MonetaryUnion>,
    issuances: Vec<Issuance>,
    denominations: Vec<Denomination>,
    cash_increments: Vec<CashIncrement>,
    redemptions: Vec<RedemptionTerms>,
    symbols: Vec<CurrencySymbol>,
    localised_names: Vec<LocalisedName>,
    alternative_names: Vec<AlternativeName>,
    digital_forms: Vec<DigitalForm>,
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
            denominations: registry.denominations().to_vec(),
            cash_increments: registry.cash_increments().to_vec(),
            redemptions: registry.redemptions().to_vec(),
            symbols: registry.symbols().to_vec(),
            localised_names: registry.localised_names().to_vec(),
            alternative_names: registry.alternative_names().to_vec(),
            digital_forms: registry.digital_forms().to_vec(),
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

    #[must_use]
    pub fn denomination(mut self, one: Denomination) -> Self {
        self.denominations.push(one);
        self
    }

    #[must_use]
    pub fn cash_step(mut self, one: CashIncrement) -> Self {
        self.cash_increments.push(one);
        self
    }

    #[must_use]
    pub fn redemption(mut self, one: RedemptionTerms) -> Self {
        self.redemptions.push(one);
        self
    }

    #[must_use]
    pub fn symbol(mut self, one: CurrencySymbol) -> Self {
        self.symbols.push(one);
        self
    }

    #[must_use]
    pub fn localised_name(mut self, one: LocalisedName) -> Self {
        self.localised_names.push(one);
        self
    }

    #[must_use]
    pub fn alternative_name(mut self, one: AlternativeName) -> Self {
        self.alternative_names.push(one);
        self
    }

    #[must_use]
    pub fn digital_form(mut self, one: DigitalForm) -> Self {
        self.digital_forms.push(one);
        self
    }

    /// Refuses two definitions of one currency, two currencies of one namespace with the same code on the same day, a use told
    /// twice for the same day, a note, coin, cash step or exchange terms
    /// told twice or without sense, one symbol for two currencies that are in use together, two names of one currency in one language, and anything that names a currency which is not here.
    pub fn build(self) -> Result<CurrencyRegistry, CurrencyError> {
        let Self {
            mut definitions,
            mut changes,
            mut usages,
            mut unions,
            mut issuances,
            mut denominations,
            mut cash_increments,
            mut redemptions,
            mut symbols,
            mut localised_names,
            mut alternative_names,
            mut digital_forms,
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

        denominations.sort_by_key(Denomination::to_string);
        cash_increments.sort_by_key(|one| (one.currency.clone(), one.place, one.period.first()));
        redemptions.sort_by_key(|one| (one.currency.clone(), one.at.clone(), one.first));

        symbols.sort_by(|one, other| one.currency.cmp(&other.currency));
        localised_names.sort_by(|one, other| {
            (&one.currency, &one.language).cmp(&(&other.currency, &other.language))
        });
        alternative_names
            .sort_by(|one, other| (&one.currency, &one.name).cmp(&(&other.currency, &other.name)));
        digital_forms
            .sort_by(|one, other| (&one.currency, &one.name).cmp(&(&other.currency, &other.name)));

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
        for one in &denominations {
            one.check()?;
        }
        for pair in denominations.windows(2) {
            if pair[0].to_string() == pair[1].to_string() {
                return Err(CurrencyError::InvalidDenomination(pair[0].to_string()));
            }
        }
        for one in &cash_increments {
            one.check()?;
        }
        for pair in cash_increments.windows(2) {
            let same = pair[0].currency == pair[1].currency && pair[0].place == pair[1].place;
            if same && pair[0].period.overlaps(pair[1].period) {
                return Err(CurrencyError::InvalidDefinition(format!(
                    "the cash step of {} in {}",
                    pair[0].currency, pair[0].place
                )));
            }
        }
        for one in &redemptions {
            one.check()?;
        }
        for one in &symbols {
            one.check()?;
        }
        for (at, one) in symbols.iter().enumerate() {
            let clashes = symbols[at + 1..].iter().any(|other| {
                let period = |id| by_id.get(id).map(|&at: &usize| definitions[at].period);
                let together = match (period(&one.currency), period(&other.currency)) {
                    (Some(one), Some(other)) => one.overlaps(other),
                    _ => false,
                };
                one.currency == other.currency || (one.symbol == other.symbol && together)
            });
            if clashes {
                let named = format!("the symbol of {}", one.currency);
                return Err(CurrencyError::InvalidDefinition(named));
            }
        }
        for one in &localised_names {
            one.check()?;
        }
        for pair in localised_names.windows(2) {
            if pair[0].currency == pair[1].currency && pair[0].language == pair[1].language {
                return Err(CurrencyError::InvalidDefinition(format!(
                    "the name of {} in {}",
                    pair[0].currency, pair[0].language
                )));
            }
        }
        for one in &alternative_names {
            one.check()?;
        }
        for one in &digital_forms {
            one.check()?;
        }
        let named = changes
            .iter()
            .flat_map(|change| [change.from(), change.to()])
            .chain(usages.iter().map(|one| &one.currency))
            .chain(unions.iter().map(MonetaryUnion::currency))
            .chain(issuances.iter().map(|one| &one.currency))
            .chain(denominations.iter().map(|one| &one.currency))
            .chain(cash_increments.iter().map(|one| &one.currency))
            .chain(redemptions.iter().map(|one| &one.currency))
            .chain(symbols.iter().map(|one| &one.currency))
            .chain(localised_names.iter().map(|one| &one.currency))
            .chain(alternative_names.iter().map(|one| &one.currency))
            .chain(digital_forms.iter().map(|one| &one.currency));
        for id in named {
            if !by_id.contains_key(id) {
                return Err(CurrencyError::UnknownCurrency(id.to_string()));
            }
        }
        let mut registry = CurrencyRegistry {
            definitions,
            changes,
            usages,
            unions,
            issuances,
            denominations,
            cash_increments,
            redemptions,
            symbols,
            localised_names,
            alternative_names,
            digital_forms,
            by_id,
            by_code,
            snapshot: RegistrySnapshotId::default(),
        };
        registry.snapshot = digest_of(&registry);
        Ok(registry)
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

    #[test]
    fn a_symbol_stands_for_one_currency_and_a_language_has_one_name() {
        let from = || RegistryBuilder::from_registry(bundled());
        let mut sign = bundled().symbols()[0].clone();
        assert!(from().symbol(sign.clone()).build().is_err(), "told twice");
        sign.currency = CurrencyId::parse("iso4217/KWD").expect("an identity");
        let taken = from().symbol(sign.clone()).build();
        assert!(matches!(taken, Err(CurrencyError::InvalidDefinition(_))));
        // the short one may be shared
        sign.symbol = "KD".into();
        assert!(from().symbol(sign.clone()).build().is_ok());
        sign.symbol = "5".into();
        assert!(from().symbol(sign).build().is_err(), "a sign is no figure");
        let name = bundled().localised_names()[0].clone();
        assert!(from().localised_name(name).build().is_err());
    }

    #[test]
    fn a_note_worth_nothing_or_told_twice_is_refused() {
        let note = bundled().denominations()[0].clone();
        let with = |note| {
            let builder = RegistryBuilder::from_registry(bundled());
            builder.denomination(note).build().map(|_| ())
        };
        let twice = with(note.clone());
        assert!(matches!(twice, Err(CurrencyError::InvalidDenomination(_))));
        let mut worthless = note.clone();
        worthless.face = vimbai_common::Money::zero();
        assert!(matches!(
            with(worthless),
            Err(CurrencyError::InvalidDenomination(_))
        ));
        let mut another = note;
        another.series = "another".into();
        assert!(with(another).is_ok());
    }

    #[test]
    fn a_place_has_one_cash_step_at_a_time() {
        let step = bundled().cash_increments()[0].clone();
        let twice = RegistryBuilder::from_registry(bundled()).cash_step(step.clone());
        assert!(twice.build().is_err());
        let mut none = step;
        none.step = vimbai_common::Money::zero();
        let none = RegistryBuilder::from_registry(bundled()).cash_step(none);
        assert!(none.build().is_err());
        let mut backwards = bundled().redemptions()[0].clone();
        backwards.last = backwards.first.plus_days(-1).ok();
        let backwards = RegistryBuilder::from_registry(bundled()).redemption(backwards);
        assert!(backwards.build().is_err());
    }
}

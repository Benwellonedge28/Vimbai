//! A unit that is not known to everybody.

use std::collections::BTreeSet;

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::definition::UnitDefinition;
use crate::dimensions::semantic::QuantityKind;
use crate::dimensions::DimensionVector;
use crate::identity::{UnitDefinitionId, UnitId};
use crate::prefixes::PrefixPolicy;
use crate::quantities::Quantity;
use crate::registry::{bundled, RegistryBuilder};
use crate::UnitError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meaning {
    /// One of it is so much of a unit that is known.
    Exactly(Quantity),
    /// It is counted, and cannot be turned into anything else.
    Counted,
}

/// For example a basket of 12 kg on one market. Another market may have another basket, in its own namespace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomUnit {
    /// Such as `mbare.basket/basket`. A namespace that Vimbai uses itself is refused.
    pub id: UnitId,
    pub edition: u32,
    pub symbol: String,
    pub one: String,
    pub many: String,
    pub meaning: Meaning,
    pub source: String,
}

impl RegistryBuilder {
    pub fn custom(self, unit: &CustomUnit, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        let known = bundled();
        if known
            .units()
            .any(|one| one.id.unit().namespace() == unit.id.namespace())
        {
            return Err(UnitError::Collision(unit.id.namespace().to_owned()));
        }
        // nobody may give kg another meaning. A name of several units, such as gallon, is taken as well
        for text in [&unit.symbol, &unit.one, &unit.many] {
            if !matches!(known.find(text, budget), Err(UnitError::UnknownUnit(_))) {
                return Err(UnitError::Collision(text.clone()));
            }
        }
        if unit.source.trim().is_empty() {
            return Err(UnitError::InvalidDefinition(format!(
                "{} without a source",
                unit.id
            )));
        }
        let (kind, size) = match &unit.meaning {
            Meaning::Exactly(quantity) => {
                if quantity.unit().terms().any(|(one, _)| one.zero.is_some()) {
                    return Err(UnitError::ReadingOrDifference(quantity.unit().to_string()));
                }
                let kind = quantity
                    .unit()
                    .alone()
                    .map_or("custom", |one| one.kind.name());
                (
                    QuantityKind::of(kind, quantity.unit().dimensions().clone()),
                    quantity.value().times(quantity.unit().size(), budget)?,
                )
            }
            Meaning::Counted => (
                QuantityKind::of("custom", DimensionVector::of_its_own(&unit.id.to_string())),
                Rational::from_integer(1.into()),
            ),
        };
        self.unit(UnitDefinition {
            id: UnitDefinitionId::new(unit.id.clone(), unit.edition)?,
            symbol: unit.symbol.clone(),
            one: unit.one.clone(),
            many: unit.many.clone(),
            aliases: BTreeSet::new(),
            kind,
            size,
            zero: None,
            prefixes: PrefixPolicy::None,
            source: unit.source.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    fn basket(namespace: &str, meaning: Meaning) -> CustomUnit {
        CustomUnit {
            id: UnitId::new(namespace, "basket").expect("an identity"),
            edition: 1,
            symbol: "bskt".into(),
            one: "market basket".into(),
            many: "market baskets".into(),
            meaning,
            source: "the market".into(),
        }
    }

    fn with(units: &[CustomUnit]) -> Result<crate::registry::UnitRegistry, UnitError> {
        let mut builder = RegistryBuilder::from_registry(bundled());
        for unit in units {
            builder = builder.custom(unit, &mut budget())?;
        }
        builder.build(&mut budget())
    }

    #[test]
    fn two_markets_may_have_their_own_basket_and_neither_is_guessed() {
        let both = with(&[
            basket("market.north", Meaning::Exactly(of("9", "kg"))),
            basket("market.south", Meaning::Exactly(of("12", "kg"))),
        ])
        .expect("a register");
        assert!(matches!(
            both.read("bskt", &mut budget()),
            Err(UnitError::AmbiguousUnit { units, .. }) if units.len() == 2
        ));
        let south = both
            .read("market.south/basket", &mut budget())
            .expect("a unit");
        let two = Quantity::parse("2", south, &mut budget()).expect("a figure");
        assert_eq!(
            two.convert(of("1", "kg").unit(), &mut budget()),
            Ok(of("24", "kg"))
        );
        assert_ne!(both.snapshot_id(), bundled().snapshot_id());
    }

    #[test]
    fn what_is_only_counted_becomes_nothing_else() {
        let own = with(&[basket("market.north", Meaning::Counted)]).expect("a register");
        let unit = own.read("bskt", &mut budget()).expect("a unit");
        let one = Quantity::parse("1", unit, &mut budget()).expect("a figure");
        assert!(one.convert(of("1", "kg").unit(), &mut budget()).is_err());
        assert!(one.convert(of("1", "item").unit(), &mut budget()).is_err());
    }

    #[test]
    fn known_units_cannot_be_given_another_meaning() {
        let meaning = || Meaning::Exactly(of("2", "kg"));
        assert!(with(&[basket("si", meaning())]).is_err());
        for taken in ["kg", "gallon", "basket", "MW"] {
            let mut unit = basket("market.north", meaning());
            unit.symbol = taken.into();
            assert!(
                matches!(with(&[unit]), Err(UnitError::Collision(_))),
                "{taken}"
            );
        }
        let mut unit = basket("market.north", meaning());
        unit.source = " ".into();
        assert!(with(&[unit]).is_err());
        assert!(with(&[basket("market.north", Meaning::Exactly(of("1", "\u{b0}C")))]).is_err());
        assert!(with(&[basket("market.north", Meaning::Exactly(of("0", "kg")))]).is_err());
    }
}

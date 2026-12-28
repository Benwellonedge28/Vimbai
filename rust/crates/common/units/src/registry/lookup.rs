//! Finding a unit by what somebody wrote.

use std::sync::Arc;

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::numeric::integer::power_of_ten;
use vimbai_common::validation::WorkBudget;

use super::UnitRegistry;
use crate::definition::UnitDefinition;
use crate::identity::{UnitDefinitionId, UnitId};
use crate::prefixes::{split, Prefix, PrefixPolicy};
use crate::UnitError;

type Found = Vec<(Option<Prefix>, Arc<UnitDefinition>)>;

impl UnitRegistry {
    /// By identity: `imperial/gallon` or `si/kilogram`.
    pub fn by_id(
        &self,
        id: &UnitId,
        budget: &mut WorkBudget,
    ) -> Result<Arc<UnitDefinition>, UnitError> {
        if let Some(unit) = self.units.get(id) {
            return Ok(Arc::clone(unit));
        }
        for (prefix, key) in split(id.key(), true) {
            let plain = UnitId::new(id.namespace(), key)?;
            if let Some(unit) = self
                .units
                .get(&plain)
                .filter(|one| prefix.fits(one.prefixes))
            {
                return with_prefix(prefix, unit, budget);
            }
        }
        Err(UnitError::UnknownUnit(id.to_string()))
    }

    /// The edition a record was made with. Another edition is never used instead.
    pub fn by_definition(
        &self,
        id: &UnitDefinitionId,
        budget: &mut WorkBudget,
    ) -> Result<Arc<UnitDefinition>, UnitError> {
        let unit = self.by_id(id.unit(), budget)?;
        if unit.id == *id {
            Ok(unit)
        } else {
            Err(UnitError::UnknownEdition(id.to_string()))
        }
    }

    /// By identity, sign or name. A sign goes before a sign with a prefix, so `min` is a minute and not a thousandth of an inch, and both go
    /// before a name. When two units are written the same way, both are named and neither is chosen.
    pub fn find(
        &self,
        text: &str,
        budget: &mut WorkBudget,
    ) -> Result<Arc<UnitDefinition>, UnitError> {
        let text = text.trim();
        if let Ok(id) = UnitId::parse(text) {
            return self.by_id(&id, budget);
        }
        let small = text.to_lowercase();
        let ways: [&dyn Fn() -> Found; 4] = [
            &|| self.whole(|one| one.symbol == text),
            &|| {
                self.prefixed(text, false, |one, rest| {
                    one.symbol == rest || one.aliases.contains(rest)
                })
            },
            &|| self.whole(|one| one.aliases.contains(text) || is_named(one, &small)),
            &|| self.prefixed(&small, true, is_named),
        ];
        for way in ways {
            let found = way();
            match found.as_slice() {
                [] => {}
                [(None, unit)] => return Ok(Arc::clone(unit)),
                [(Some(prefix), unit)] => return with_prefix(*prefix, unit, budget),
                several => {
                    let name = |(prefix, unit): &(Option<Prefix>, Arc<UnitDefinition>)| {
                        let prefix = prefix.map_or("", |prefix| prefix.name);
                        let id = unit.id.unit();
                        format!("{}/{prefix}{}", id.namespace(), id.key())
                    };
                    return Err(UnitError::AmbiguousUnit {
                        text: text.to_owned(),
                        units: several.iter().map(name).collect(),
                    });
                }
            }
        }
        Err(UnitError::UnknownUnit(text.to_owned()))
    }

    fn whole(&self, fits: impl Fn(&UnitDefinition) -> bool) -> Found {
        self.units
            .values()
            .filter(|one| fits(one))
            .map(|one| (None, Arc::clone(one)))
            .collect()
    }

    fn prefixed(
        &self,
        text: &str,
        by_name: bool,
        fits: impl Fn(&UnitDefinition, &str) -> bool,
    ) -> Found {
        let mut found = Vec::new();
        for (prefix, rest) in split(text, by_name) {
            let units = self.units.values();
            for unit in units.filter(|one| prefix.fits(one.prefixes) && fits(one, rest)) {
                found.push((Some(prefix), Arc::clone(unit)));
            }
        }
        found
    }
}

fn is_named(unit: &UnitDefinition, small: &str) -> bool {
    unit.one.to_lowercase() == small
        || unit.many.to_lowercase() == small
        // a sign is not a name: `MM` is not a millimetre
        || unit
            .aliases
            .iter()
            .any(|one| one.len() > 3 && one.to_lowercase() == small)
}

/// The kilogram from the gram.
fn with_prefix(
    prefix: Prefix,
    unit: &UnitDefinition,
    budget: &mut WorkBudget,
) -> Result<Arc<UnitDefinition>, UnitError> {
    let places = u64::from(prefix.power.unsigned_abs());
    let factor = Rational::from_integer(if prefix.base == 10 {
        power_of_ten(places, budget)?
    } else {
        // the largest is 2^80
        (1_u128 << places.min(127)).into()
    });
    let size = if prefix.power < 0 {
        unit.size.over(&factor, budget)?
    } else {
        unit.size.times(&factor, budget)?
    };
    let id = unit.id.unit();
    let id = UnitId::new(id.namespace(), &format!("{}{}", prefix.name, id.key()))?;
    Ok(Arc::new(UnitDefinition {
        id: UnitDefinitionId::new(id, unit.id.edition())?,
        symbol: format!("{}{}", prefix.symbol, unit.symbol),
        one: format!("{}{}", prefix.name, unit.one),
        many: format!("{}{}", prefix.name, unit.many),
        aliases: std::collections::BTreeSet::new(),
        kind: unit.kind.clone(),
        size,
        zero: None,
        prefixes: PrefixPolicy::None,
        source: unit.source.clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;
    use crate::tests::budget;

    fn found(text: &str) -> String {
        match bundled().find(text, &mut budget()) {
            Ok(unit) => unit.id.unit().to_string(),
            Err(UnitError::AmbiguousUnit { units, .. }) => units.join(" or "),
            Err(error) => error.code().to_owned(),
        }
    }

    #[test]
    fn a_unit_is_found_by_identity_sign_and_name() {
        for (text, unit) in [
            ("kg", "si/kilogram"),
            ("Kilograms", "si/kilogram"),
            ("si/kilogram", "si/kilogram"),
            ("kWh", "metric/kilowatt_hour"),
            ("mL", "metric/millilitre"),
            ("ml", "metric/millilitre"),
            ("\u{b5}g", "si/microgram"),
            ("MiB", "information/mebibyte"),
            ("US gallons", "us_customary/gallon"),
            ("each", "count/item"),
            ("pcs", "count/item"),
            ("Boxes", "package/box"),
            ("m", "si/metre"),
            // a sign of its own goes before a prefix
            ("min", "metric/minute"),
            ("ft", "international/foot"),
            ("Pa", "si/pascal"),
            ("cd", "si/candela"),
            ("mmol", "si/millimole"),
        ] {
            assert_eq!(found(text), unit, "{text}");
        }
    }

    #[test]
    fn capitals_change_the_unit() {
        assert_eq!(found("mW"), "si/milliwatt");
        assert_eq!(found("MW"), "si/megawatt");
        assert_eq!(found("KG"), "unit.unknown");
    }

    #[test]
    fn what_can_mean_two_things_is_not_chosen() {
        assert_eq!(found("gal"), "imperial/gallon or us_customary/gallon");
        assert_eq!(found("gallon"), "imperial/gallon or us_customary/gallon");
        assert_eq!(found("ton"), "imperial/ton or us_customary/ton");
        assert_eq!(
            found("horsepower"),
            "international/horsepower or metric/horsepower"
        );
        assert_eq!(found("smoot"), "unit.unknown");
        // only information takes binary prefixes, and a dozen takes none
        assert_eq!(found("Kig"), "unit.unknown");
        assert_eq!(found("kilodozen"), "unit.unknown");
    }

    #[test]
    fn no_sign_with_a_prefix_can_be_read_as_two_units() {
        for unit in bundled()
            .units()
            .filter(|one| one.prefixes != PrefixPolicy::None)
        {
            for sign in [
                "k", "M", "G", "m", "c", "d", "da", "h", "\u{b5}", "n", "p", "T", "P",
            ] {
                let text = format!("{sign}{}", unit.symbol);
                if text == "pt" {
                    continue; // a pint, of which there are two, and nobody weighs in picotonnes
                }
                let read = bundled().find(&text, &mut budget());
                assert!(read.is_ok(), "{text}: {read:?}");
            }
        }
    }

    #[test]
    fn an_edition_that_is_not_there_is_refused() {
        let kilogram = UnitId::parse("si/kilogram").expect("an identity");
        let one = |edition| {
            let id = UnitDefinitionId::new(kilogram.clone(), edition).expect("an identity");
            bundled().by_definition(&id, &mut budget())
        };
        assert!(one(1).is_ok());
        assert!(matches!(one(2), Err(UnitError::UnknownEdition(_))));
    }
}

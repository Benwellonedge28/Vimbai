//! Putting a register together, with every check that needs more than one unit.

use std::collections::BTreeMap;
use std::sync::Arc;

use vimbai_common::validation::WorkBudget;

use super::snapshots::digest_of;
use super::UnitRegistry;
use crate::categories::commercial::COUNTED;
use crate::categories::digital::INFORMATION;
use crate::categories::environmental::CARBON;
use crate::categories::financial::OWNED;
use crate::categories::labour::WORKED;
use crate::definition::UnitDefinition;
use crate::identity::UnitId;
use crate::packaging::PACKAGES;
use crate::ratios::RATIOS;
use crate::systems::imperial::{IMPERIAL, INTERNATIONAL, TROY};
use crate::systems::si::{
    ACCEPTED, ACCEPTED_WITH_PREFIXES, BASE, DERIVED, DERIVED_WITHOUT_PREFIXES,
};
use crate::systems::system_definition::Table;
use crate::systems::us_customary::US_CUSTOMARY;
use crate::UnitError;

const TABLES: [&Table; 15] = [
    &BASE,
    &DERIVED,
    &DERIVED_WITHOUT_PREFIXES,
    &ACCEPTED,
    &ACCEPTED_WITH_PREFIXES,
    &INTERNATIONAL,
    &IMPERIAL,
    &US_CUSTOMARY,
    &TROY,
    &COUNTED,
    &INFORMATION,
    &WORKED,
    &OWNED,
    &CARBON,
    &RATIOS,
];

#[derive(Clone, Debug, Default)]
pub struct RegistryBuilder {
    units: BTreeMap<UnitId, Arc<UnitDefinition>>,
}

impl RegistryBuilder {
    /// The units everybody knows.
    pub fn known(budget: &mut WorkBudget) -> Result<Self, UnitError> {
        let mut builder = Self::default();
        for table in TABLES.into_iter().chain([&PACKAGES]) {
            for unit in table.read(budget)? {
                builder = builder.unit(unit)?;
            }
        }
        Ok(builder)
    }

    /// Those of another register, to add to.
    pub fn from_registry(registry: &UnitRegistry) -> Self {
        Self {
            units: registry.units.clone(),
        }
    }

    pub(crate) fn unit(mut self, unit: UnitDefinition) -> Result<Self, UnitError> {
        let wrong = |what: &str| Err(UnitError::InvalidDefinition(format!("{} {what}", unit.id)));
        if [&unit.symbol, &unit.one, &unit.many]
            .iter()
            .any(|text| text.trim().is_empty())
        {
            return wrong("without a sign or a name");
        }
        if unit.size.numerator() <= &0.into() {
            return wrong("without a size above zero");
        }
        let id = unit.id.unit().clone();
        if self.units.contains_key(&id) {
            return Err(UnitError::Collision(id.to_string()));
        }
        self.units.insert(id, Arc::new(unit));
        Ok(self)
    }

    pub fn build(self, budget: &mut WorkBudget) -> Result<UnitRegistry, UnitError> {
        let snapshot = digest_of(&self.units, budget)?;
        Ok(UnitRegistry {
            units: self.units,
            snapshot,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;
    use crate::tests::budget;

    #[test]
    fn one_identity_is_never_given_twice() {
        let known = RegistryBuilder::from_registry(bundled());
        let metre = bundled().units().next().expect("a unit").clone();
        assert!(matches!(known.unit(metre), Err(UnitError::Collision(_))));
    }

    #[test]
    fn a_unit_needs_a_name_and_a_size() {
        let mut unit = bundled().units().next().expect("a unit").clone();
        unit.many = " ".into();
        assert!(RegistryBuilder::default().unit(unit.clone()).is_err());
        unit.many = "many".into();
        unit.size = vimbai_common::numeric::fractions::Rational::from_integer(0.into());
        assert!(RegistryBuilder::default().unit(unit).is_err());
    }

    #[test]
    fn the_same_units_give_the_same_identity_and_others_another() {
        let again = RegistryBuilder::known(&mut budget()).expect("units");
        let again = again.build(&mut budget()).expect("a register");
        assert_eq!(again.snapshot_id(), bundled().snapshot_id());
        let mut fewer = RegistryBuilder::from_registry(bundled());
        let first = fewer.units.keys().next().expect("a unit").clone();
        fewer.units.remove(&first);
        let fewer = fewer.build(&mut budget()).expect("a register");
        assert_ne!(fewer.snapshot_id(), bundled().snapshot_id());
    }
}

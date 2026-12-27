//! What a unit can be turned into.

use crate::definition::UnitDefinition;
use crate::derived::Unit;
use crate::registry::UnitRegistry;

impl UnitRegistry {
    /// Every unit on record with the same dimensions.
    pub fn compatible<'a>(&'a self, unit: &'a Unit) -> impl Iterator<Item = &'a UnitDefinition> {
        self.units()
            .filter(|one| one.kind.dimensions() == unit.dimensions())
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::bundled;
    use crate::tests::of;

    #[test]
    fn a_mass_goes_with_masses_only() {
        let unit = of("1", "kg");
        let found: Vec<_> = bundled().compatible(unit.unit()).collect();
        assert!(found.len() > 8);
        assert!(found.iter().all(|one| one.kind.name() == "mass"));
        let bag = of("1", "bag");
        assert_eq!(bundled().compatible(bag.unit()).count(), 1);
    }
}

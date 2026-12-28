//! By a part of a name.

use crate::definition::UnitDefinition;
use crate::registry::UnitRegistry;

impl UnitRegistry {
    /// Units that have these letters in a name, a sign or their identity. Units with prefixes are not listed, but the unit without one is.
    pub fn search<'a>(&'a self, text: &str) -> impl Iterator<Item = &'a UnitDefinition> {
        let small = text.trim().to_lowercase();
        self.units().filter(move |unit| {
            let has = |text: &str| text.to_lowercase().contains(&small);
            has(&unit.one)
                || has(&unit.many)
                || has(&unit.symbol)
                || has(unit.id.unit().key())
                || unit.aliases.iter().any(|one| has(one))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::bundled;

    #[test]
    fn a_part_of_a_name_is_enough() {
        let keys = |text: &str| -> Vec<String> {
            let found = bundled().search(text);
            found.map(|one| one.id.unit().to_string()).collect()
        };
        assert_eq!(keys("Gallon"), ["imperial/gallon", "us_customary/gallon"]);
        assert!(keys("feet").contains(&"international/foot".to_owned()));
        assert!(keys("smoot").is_empty());
    }
}

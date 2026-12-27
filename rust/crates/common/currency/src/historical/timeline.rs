//! Before and after.

use crate::identity::CurrencyId;
use crate::redenomination::Redenomination;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// The change that ended this currency. `None` when none is recorded, which does not prove that there was none.
    pub fn successor(&self, id: &CurrencyId) -> Option<&Redenomination> {
        self.redenominations().iter().find(|one| one.from() == id)
    }

    /// The changes that led to this currency. The euro has many.
    pub fn predecessors<'a>(
        &'a self,
        id: &'a CurrencyId,
    ) -> impl Iterator<Item = &'a Redenomination> + 'a {
        self.redenominations()
            .iter()
            .filter(move |one| one.to() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn the_money_of_zimbabwe_is_followed_from_the_first_dollar_to_the_zig() {
        let registry = bundled();
        let mut at = CurrencyId::parse("historical/ZWD").expect("an identity");
        let mut ratios = Vec::new();
        while let Some(change) = registry.successor(&at) {
            ratios.push(change.ratio().old_units().to_every_place());
            at = change.to().clone();
        }
        assert_eq!(ratios, ["1000.00", "10000000000.00", "1000000000000.00"]);
        // the dollar of 2009 was given up, not changed into the one of 2019, so the line stops
        assert_eq!(at.to_string(), "historical/ZWL.2009");

        let later = CurrencyId::parse("historical/ZWL.2019").expect("an identity");
        let change = registry.successor(&later).expect("the change of 2024");
        assert_eq!(change.to().to_string(), "iso4217/ZWG");
        assert_eq!(change.ratio().old_units().to_every_place(), "2498.7242");
        assert_eq!(registry.predecessors(change.to()).count(), 1);
    }
}

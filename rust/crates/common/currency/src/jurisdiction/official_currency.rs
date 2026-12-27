//! The money of a place on a day.

use vimbai_common::temporal::CivilDate;

use super::{JurisdictionReference, UsageRole};
use crate::definition::CurrencyDefinition;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// The money that is official in a place on a day. There may be two, as in Panama or in the month of a changeover, and nothing
    /// is chosen among them. Empty when it is not recorded.
    pub fn official_in(
        &self,
        place: JurisdictionReference,
        on: CivilDate,
    ) -> Vec<&CurrencyDefinition> {
        self.used_in(place, on)
            .into_iter()
            .filter(|one| one.role != UsageRole::LegalTender)
            .filter_map(|one| self.by_identity(&one.currency))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    fn official(place: &str, year: u16, month: u8, day: u8) -> Vec<String> {
        let place = JurisdictionReference::read(place).expect("a place");
        let day = CivilDate::new(year, month, day).expect("a day");
        let found = bundled().official_in(place, day);
        found.iter().map(|one| one.currency().to_string()).collect()
    }

    #[test]
    fn a_place_keeps_the_money_of_its_day() {
        assert_eq!(official("ZW", 2020, 6, 1), ["historical/ZWL.2019"]);
        assert_eq!(official("ZW", 2025, 6, 1), ["iso4217/ZWG"]);
        assert_eq!(official("BG", 2025, 12, 31), ["historical/BGN"]);
        assert_eq!(
            official("BG", 2026, 1, 15),
            ["historical/BGN", "iso4217/EUR"]
        );
        assert_eq!(official("BG", 2026, 2, 1), ["iso4217/EUR"]);
        assert_eq!(official("EC", 2026, 2, 1), ["iso4217/USD"]);
        // what is not recorded is not filled in with a neighbour
        assert!(official("HR", 2020, 1, 1).is_empty());
        assert!(official("QQ", 2026, 1, 1).is_empty());
    }
}

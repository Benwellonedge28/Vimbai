//! The notes and coins of a currency on a day.

use std::cmp::Reverse;

use vimbai_common::temporal::CivilDate;

use super::Denomination;
use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// What is accepted on a day, the largest first, a note before a coin of the same value. Two series of one value are both
    /// there. Empty when nothing is recorded, which does not mean that there are none.
    pub fn accepted_on(&self, currency: &CurrencyId, day: CivilDate) -> Vec<&Denomination> {
        let mut found: Vec<_> = self
            .denominations()
            .iter()
            .filter(|one| one.currency == *currency && one.accepted.includes(day))
            .collect();
        found.sort_by_key(|one| (Reverse(one.face.clone()), one.kind));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    fn faces(currency: &str, year: u16, month: u8, day: u8) -> Vec<String> {
        let id = CurrencyId::parse(currency).expect("an identity");
        let day = CivilDate::new(year, month, day).expect("a day");
        let found = bundled().accepted_on(&id, day);
        found.iter().map(|one| one.face.to_every_place()).collect()
    }

    #[test]
    fn the_notes_and_coins_are_those_of_the_day() {
        let before = ["20.00", "10.00", "5.00", "2.00", "1.00"];
        assert_eq!(faces("iso4217/ZWG", 2025, 6, 1), before);
        assert_eq!(faces("iso4217/ZWG", 2026, 6, 1)[0], "50.00");
        assert!(faces("iso4217/ZWG", 2024, 4, 4).is_empty());
        // for a year the old and the new kwacha notes were both money
        let tens = |found: Vec<String>| found.iter().filter(|face| *face == "10.00").count();
        assert_eq!(tens(faces("iso4217/ZMW", 2025, 6, 1)), 2);
        assert_eq!(tens(faces("iso4217/ZMW", 2026, 6, 1)), 1);
        assert!(faces("iso4217/TOP", 2026, 6, 1).is_empty());
    }

    #[test]
    fn every_note_and_coin_can_be_paid_in_its_currency() {
        for one in bundled().denominations() {
            let currency = bundled().by_identity(&one.currency).expect("a currency");
            assert_eq!(
                currency.minor_units.can_be_paid(&one.face),
                Some(true),
                "{one}"
            );
        }
    }
}

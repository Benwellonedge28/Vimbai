//! Everything recorded about a place, or about a currency.

use vimbai_common::temporal::CivilDate;

use super::{CurrencyUsage, JurisdictionReference, UsageRole};
use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// Every recorded use, those that follow from the membership of a union included. A use never lasts longer than the
    /// currency itself.
    pub fn usages(&self) -> impl Iterator<Item = CurrencyUsage> + '_ {
        let shared = self.unions().iter().flat_map(|union| {
            union.members().iter().map(|member| CurrencyUsage {
                place: member.place,
                currency: union.currency().clone(),
                role: UsageRole::Union,
                period: member.period,
                source: union.source().clone(),
            })
        });
        self.own_usages()
            .iter()
            .cloned()
            .chain(shared)
            .filter_map(|mut one| {
                let currency = self.by_identity(&one.currency)?;
                one.period = one.period.within(currency.period)?;
                Some(one)
            })
    }

    pub fn used_in(&self, place: JurisdictionReference, on: CivilDate) -> Vec<CurrencyUsage> {
        self.usages()
            .filter(|one| one.place == place && one.period.includes(on))
            .collect()
    }

    /// Where a currency is used on a day, in the order of the places.
    pub fn places_of(&self, currency: &CurrencyId, on: CivilDate) -> Vec<CurrencyUsage> {
        let mut found: Vec<_> = self
            .usages()
            .filter(|one| one.currency == *currency && one.period.includes(on))
            .collect();
        found.sort_by_key(|one| (one.place, one.role));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    fn day(year: u16, month: u8, day: u8) -> CivilDate {
        CivilDate::new(year, month, day).expect("a day")
    }

    #[test]
    fn the_rand_is_money_in_its_neighbours_beside_their_own() {
        let rand = CurrencyId::parse("iso4217/ZAR").expect("an identity");
        let places: Vec<_> = bundled()
            .places_of(&rand, day(2026, 6, 1))
            .into_iter()
            .map(|one| (one.place.to_string(), one.role))
            .collect();
        let wanted = [
            ("LS".to_owned(), UsageRole::LegalTender),
            ("NA".to_owned(), UsageRole::LegalTender),
            ("ZA".to_owned(), UsageRole::Official),
        ];
        assert_eq!(places, wanted);
    }

    #[test]
    fn the_dollar_in_zimbabwe_was_interrupted() {
        let zimbabwe = JurisdictionReference::read("ZW").expect("a place");
        let dollar = CurrencyId::parse("iso4217/USD").expect("an identity");
        let accepted = |on| {
            let used = bundled().used_in(zimbabwe, on);
            used.iter().any(|one| one.currency == dollar)
        };
        assert!(accepted(day(2015, 1, 1)));
        assert!(!accepted(day(2019, 12, 1)));
        assert!(accepted(day(2026, 12, 1)));
        assert!(!accepted(day(1999, 1, 1)));
    }

    #[test]
    fn every_ordinary_money_in_use_is_used_somewhere() {
        let on = day(2026, 12, 1);
        let nowhere: Vec<_> = bundled()
            .definitions()
            .iter()
            .filter(|one| one.class.is_ordinary_money() && one.period.includes(on))
            .filter(|one| bundled().places_of(one.currency(), on).is_empty())
            .map(|one| one.code.to_string())
            .collect();
        assert_eq!(nowhere, Vec::<String>::new());
    }
}

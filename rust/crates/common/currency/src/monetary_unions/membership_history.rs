//! Who was a member on a day.

use vimbai_common::temporal::CivilDate;

use super::MonetaryUnion;
use crate::jurisdiction::JurisdictionReference;
use crate::registry::CurrencyRegistry;

impl MonetaryUnion {
    pub fn members_on(&self, day: CivilDate) -> impl Iterator<Item = JurisdictionReference> + '_ {
        self.members()
            .iter()
            .filter(move |one| one.period.includes(day))
            .map(|one| one.place)
    }
}

impl CurrencyRegistry {
    pub fn union_of(&self, place: JurisdictionReference, on: CivilDate) -> Option<&MonetaryUnion> {
        self.unions()
            .iter()
            .find(|union| union.members_on(on).any(|member| member == place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::EffectivePeriod;
    use crate::identity::CurrencyId;
    use crate::monetary_unions::Membership;
    use crate::provenance::SourceReference;
    use crate::registry::bundled;

    #[test]
    fn the_euro_area_grew_from_eleven_to_twenty_one() {
        let count = |year| {
            let day = CivilDate::new(year, 6, 1).expect("a day");
            let france = JurisdictionReference::read("FR").expect("a place");
            let union = bundled().union_of(france, day);
            union.map_or(0, |union| union.members_on(day).count())
        };
        assert_eq!(
            [1998, 1999, 2001, 2015, 2023, 2026].map(count),
            [0, 11, 12, 19, 20, 21]
        );
    }

    #[test]
    fn nobody_is_a_member_twice() {
        let place = JurisdictionReference::read("FR").expect("a place");
        let member = Membership {
            place,
            period: EffectivePeriod::NOT_RECORDED,
        };
        let union = |members| {
            let euro = CurrencyId::parse("iso4217/EUR").expect("an identity");
            let source = SourceReference::new("a test").expect("a source");
            MonetaryUnion::new("A union", euro, members, source)
        };
        assert!(union(vec![member]).is_ok());
        assert!(union(vec![member, member]).is_err());
    }
}

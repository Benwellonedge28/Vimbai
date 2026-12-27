//! Where money that has ended can still be handed in.

use vimbai_common::temporal::CivilDate;

use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::registry::CurrencyRegistry;
use crate::standards::iso_4217::day;
use crate::CurrencyError;

/// One place to hand it in. The rate is that of the [`Redenomination`](super::Redenomination).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedemptionTerms {
    pub currency: CurrencyId,
    pub at: String,
    pub first: CivilDate,
    /// `None` when the source says that there is no time limit. When the limit is not known, no terms are recorded.
    pub last: Option<CivilDate>,
    pub source: SourceReference,
}

impl RedemptionTerms {
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.at.trim().is_empty() || self.last.is_some_and(|last| last < self.first) {
            let named = format!("the exchange of {}", self.currency);
            return Err(CurrencyError::InvalidEffectivePeriod(named));
        }
        Ok(())
    }

    pub fn open_on(&self, day: CivilDate) -> bool {
        self.first <= day && self.last.is_none_or(|last| day <= last)
    }
}

/// Currency, where, first day, last day, source.
type Row = (
    &'static str,
    &'static str,
    (u16, u8, u8),
    Option<(u16, u8, u8)>,
    &'static str,
);

const TERMS: &[Row] = &[
    (
        "historical/ANG",
        "commercial banks",
        (2025, 3, 31),
        Some((2026, 3, 31)),
        "Centrale Bank van Curaçao en Sint Maarten, exchange procedure",
    ),
    (
        "historical/ANG",
        "the Centrale Bank van Curaçao en Sint Maarten",
        (2025, 3, 31),
        Some((2055, 3, 31)),
        "Centrale Bank van Curaçao en Sint Maarten, exchange procedure",
    ),
    (
        "historical/BGN",
        "the Bulgarian National Bank",
        (2026, 1, 1),
        None,
        "Bulgarian National Bank; European Central Bank, changeover in Bulgaria",
    ),
];

pub(crate) fn every_redemption() -> Result<Vec<RedemptionTerms>, CurrencyError> {
    TERMS
        .iter()
        .map(|&(currency, at, first, last, source)| {
            Ok(RedemptionTerms {
                currency: CurrencyId::parse(currency)?,
                at: at.to_owned(),
                first: day(first)?,
                last: last.map(day).transpose()?,
                source: SourceReference::new(source)?,
            })
        })
        .collect()
}

impl CurrencyRegistry {
    /// Where a currency can be handed in on a day. Empty when nothing is recorded, which does not mean that it is worthless.
    pub fn exchanged_at<'a>(
        &'a self,
        currency: &'a CurrencyId,
        on: CivilDate,
    ) -> impl Iterator<Item = &'a RedemptionTerms> + 'a {
        self.redemptions()
            .iter()
            .filter(move |one| one.currency == *currency && one.open_on(on))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn money_that_ended_may_still_be_handed_in() {
        let open = |currency: &str, year, month, of_month| {
            let id = CurrencyId::parse(currency).expect("an identity");
            let on = CivilDate::new(year, month, of_month).expect("a day");
            bundled().exchanged_at(&id, on).count()
        };
        assert_eq!(open("historical/ANG", 2026, 3, 31), 2);
        assert_eq!(open("historical/ANG", 2026, 4, 1), 1);
        assert_eq!(open("historical/ANG", 2055, 4, 1), 0);
        assert_eq!(open("historical/BGN", 2199, 1, 1), 1);
        assert_eq!(open("historical/ZWD", 2026, 1, 1), 0);
    }
}

//! The smallest step a total is paid in when it is paid in cash.

use vimbai_common::temporal::CivilDate;
use vimbai_common::Money;

use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::jurisdiction::JurisdictionReference;
use crate::provenance::SourceReference;
use crate::registry::CurrencyRegistry;
use crate::standards::iso_4217::day;
use crate::CurrencyError;

/// A custom or law of one place: a euro is paid to the cent in Germany and to five cents in Finland. It holds for the total paid in
/// cash, not for a price, a line of an invoice or a payment by card, and who bears the difference is not decided here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashIncrement {
    pub currency: CurrencyId,
    pub place: JurisdictionReference,
    pub step: Money,
    pub period: EffectivePeriod,
    pub source: SourceReference,
}

impl CashIncrement {
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.step.is_zero() || self.step.is_negative() {
            let named = format!("the cash step of {} in {}", self.currency, self.place);
            return Err(CurrencyError::InvalidDefinition(named));
        }
        Ok(())
    }
}

/// Currency, places, step, first day.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    Option<(u16, u8, u8)>,
);

const STEPS: &[Row] = &[
    ("iso4217/AUD", "AU", "0.05", Some((1992, 2, 1))),
    ("iso4217/CAD", "CA", "0.05", Some((2013, 2, 4))),
    ("iso4217/CHF", "CH LI", "0.05", None),
    ("iso4217/CZK", "CZ", "1", Some((2008, 9, 1))),
    ("iso4217/DKK", "DK", "0.50", Some((2008, 10, 1))),
    ("iso4217/EUR", "FI", "0.05", Some((2002, 1, 1))),
    ("iso4217/EUR", "NL", "0.05", Some((2004, 9, 1))),
    ("iso4217/EUR", "BE", "0.05", Some((2019, 12, 1))),
    ("iso4217/HUF", "HU", "5", Some((2008, 3, 1))),
    ("iso4217/NOK", "NO", "1", Some((2012, 5, 1))),
    ("iso4217/NZD", "NZ", "0.10", Some((2006, 11, 1))),
    ("iso4217/SEK", "SE", "1", Some((2010, 10, 1))),
];

pub(crate) fn every_cash_increment() -> Result<Vec<CashIncrement>, CurrencyError> {
    let source = SourceReference::new("Vimbai's own table, precision/cash_increment.rs")?;
    let mut all = Vec::new();
    for (currency, places, step, first) in STEPS {
        for place in places.split(' ') {
            all.push(CashIncrement {
                currency: CurrencyId::parse(currency)?,
                place: JurisdictionReference::read(place)?,
                step: Money::parse(step)
                    .map_err(|_| CurrencyError::InvalidDefinition((*step).to_owned()))?,
                period: EffectivePeriod::new(first.map(day).transpose()?, None)?,
                source: source.clone(),
            });
        }
    }
    Ok(all)
}

impl CurrencyRegistry {
    /// `None` when none is recorded for that place, and then nothing is rounded.
    pub fn cash_increment(
        &self,
        currency: &CurrencyId,
        place: JurisdictionReference,
        on: CivilDate,
    ) -> Option<&CashIncrement> {
        self.cash_increments()
            .iter()
            .find(|one| one.currency == *currency && one.place == place && one.period.includes(on))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn cash_is_rounded_where_a_place_does_so_and_nowhere_else() {
        let step = |currency: &str, place: &str, year| {
            let currency = CurrencyId::parse(currency).expect("an identity");
            let place = JurisdictionReference::read(place).expect("a place");
            let on = CivilDate::new(year, 6, 1).expect("a day");
            let found = bundled().cash_increment(&currency, place, on);
            found.map(|one| one.step.to_every_place())
        };
        assert_eq!(step("iso4217/EUR", "FI", 2026).as_deref(), Some("0.05"));
        assert_eq!(step("iso4217/EUR", "DE", 2026), None);
        assert_eq!(step("iso4217/CAD", "CA", 2012), None);
        assert_eq!(step("iso4217/CAD", "CA", 2014).as_deref(), Some("0.05"));
        assert_eq!(step("iso4217/HUF", "HU", 2026).as_deref(), Some("5.00"));
        assert_eq!(step("iso4217/ZWG", "ZW", 2026), None);
    }
}

//! Looking a currency up.

use vimbai_common::temporal::CivilDate;

use super::CurrencyRegistry;
use crate::definition::CurrencyDefinition;
use crate::historical::{resolve, Resolution};
use crate::identity::{AlphabeticCode, CurrencyNamespace};
use crate::CurrencyError;

/// A code, and what else is known about which currency is meant.
#[derive(Clone, Debug)]
pub struct CurrencyQuery {
    pub code: AlphabeticCode,
    pub namespace: Option<CurrencyNamespace>,
    pub on: Option<CivilDate>,
}

impl CurrencyQuery {
    pub fn code(text: &str) -> Result<Self, CurrencyError> {
        Ok(Self {
            code: AlphabeticCode::read(text)?,
            namespace: None,
            on: None,
        })
    }

    #[must_use]
    pub fn on(mut self, day: CivilDate) -> Self {
        self.on = Some(day);
        self
    }

    #[must_use]
    pub fn within(mut self, namespace: CurrencyNamespace) -> Self {
        self.namespace = Some(namespace);
        self
    }
}

impl CurrencyRegistry {
    fn with_code(&self, query: &CurrencyQuery) -> Vec<&CurrencyDefinition> {
        let places = self.by_code.get(&query.code);
        places
            .into_iter()
            .flatten()
            .map(|&at| &self.definitions[at])
            .filter(|one| {
                let wanted = query.namespace.as_ref();
                wanted.is_none_or(|wanted| one.currency().namespace() == wanted)
            })
            .collect()
    }

    pub fn resolve(&self, query: &CurrencyQuery) -> Resolution<'_> {
        resolve(self.with_code(query), query.on)
    }

    /// The ordinary money a document may be written in under this code. One that has gone out of use is still found, because old
    /// documents name it; when the code was used twice, the later one answers.
    pub fn money(&self, code: &str) -> Result<&CurrencyDefinition, CurrencyError> {
        let query = CurrencyQuery::code(code)?;
        let named = || query.code.to_string();
        match self.resolve(&query) {
            Resolution::Resolved(one) => Ok(one),
            Resolution::Historical(all) => all
                .into_iter()
                .max_by_key(|one| one.period.last())
                .ok_or_else(|| CurrencyError::UnknownCurrency(named())),
            Resolution::Reserved(_) => Err(CurrencyError::NotOrdinaryMoney(named())),
            Resolution::Ambiguous(_) => Err(CurrencyError::AmbiguousCurrency(named())),
            Resolution::Unknown => Err(CurrencyError::UnknownCurrency(named())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom::custom_currency;
    use crate::registry::{bundled, RegistryBuilder};

    fn on(code: &str, year: u16, month: u8, day: u8) -> Resolution<'static> {
        let day = CivilDate::new(year, month, day).expect("a day");
        bundled().resolve(&CurrencyQuery::code(code).expect("a code").on(day))
    }

    #[test]
    fn each_currency_has_its_own_places_and_an_unknown_one_has_none() {
        let places = |code: &str| bundled().money(code).and_then(CurrencyDefinition::places);
        assert_eq!(places("jpy"), Ok(0));
        assert_eq!(places("USD"), Ok(2));
        assert_eq!(places("KWD"), Ok(3));
        assert_eq!(places("ZWG"), Ok(2));
        assert_eq!(
            places("QQQ"),
            Err(CurrencyError::UnknownCurrency("QQQ".into()))
        );
    }

    #[test]
    fn a_code_used_twice_means_the_money_of_its_day() {
        let id = |answer: Resolution<'_>| match answer {
            Resolution::Resolved(one) => one.currency().to_string(),
            other => panic!("not one currency: {other:?}"),
        };
        assert_eq!(id(on("ZWL", 2009, 3, 1)), "historical/ZWL.2009");
        assert_eq!(id(on("ZWL", 2020, 3, 1)), "historical/ZWL.2019");
        assert_eq!(id(on("ZWG", 2024, 4, 5)), "iso4217/ZWG");
        // in between nobody used it, and it is not turned into its neighbour
        assert!(matches!(on("ZWL", 2016, 1, 1), Resolution::Historical(both) if both.len() == 2));
        assert!(matches!(on("ZWG", 2024, 4, 4), Resolution::Historical(_)));
        // an old document that says only ZWL means the later one
        let named = bundled().money("ZWL").expect("a currency");
        assert_eq!(named.currency().to_string(), "historical/ZWL.2019");
    }

    #[test]
    fn gold_and_the_codes_set_aside_are_not_ordinary_money() {
        for code in ["XAU", "XDR", "XTS", "XXX"] {
            let answer = bundled().money(code);
            assert_eq!(answer, Err(CurrencyError::NotOrdinaryMoney(code.into())));
        }
    }

    #[test]
    fn an_own_money_named_usd_does_not_become_the_dollar() {
        let own = custom_currency("USD", "Our token", 0).expect("a currency");
        let both = RegistryBuilder::from_registry(bundled())
            .currency(own)
            .build()
            .expect("a register");
        let ambiguous = Err(CurrencyError::AmbiguousCurrency("USD".into()));
        assert_eq!(both.money("USD"), ambiguous);
        let official = CurrencyNamespace::new(CurrencyNamespace::ISO).expect("a namespace");
        let query = CurrencyQuery::code("USD").expect("a code").within(official);
        assert!(
            matches!(both.resolve(&query), Resolution::Resolved(one) if one.name == "US Dollar")
        );
        assert!(bundled().money("USD").is_ok(), "the first register changed");
    }
}

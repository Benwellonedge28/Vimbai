//! The names of a currency in other languages, for one and for many.

use super::LanguageReference;
use crate::identity::CurrencyId;
use crate::CurrencyError;

/// `one` as in "1 euro", `many` as in "5 euros".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalisedName {
    pub currency: CurrencyId,
    pub language: LanguageReference,
    pub one: String,
    pub many: String,
}

impl LocalisedName {
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.one.trim().is_empty() || self.many.trim().is_empty() {
            let named = format!("the name of {} in {}", self.currency, self.language);
            return Err(CurrencyError::InvalidDefinition(named));
        }
        Ok(())
    }
}

/// Language, code, one, many.
const NAMES: &[(&str, &str, &str, &str)] = &[
    ("en", "BWP", "pula", "pula"),
    ("en", "CAD", "Canadian dollar", "Canadian dollars"),
    ("en", "CHF", "Swiss franc", "Swiss francs"),
    ("en", "CNY", "yuan", "yuan"),
    ("en", "EUR", "euro", "euros"),
    ("en", "GBP", "pound sterling", "pounds sterling"),
    ("en", "INR", "Indian rupee", "Indian rupees"),
    ("en", "JPY", "yen", "yen"),
    ("en", "KES", "Kenyan shilling", "Kenyan shillings"),
    ("en", "MZN", "metical", "meticais"),
    ("en", "NAD", "Namibian dollar", "Namibian dollars"),
    ("en", "NGN", "naira", "naira"),
    ("en", "USD", "US dollar", "US dollars"),
    ("en", "ZAR", "rand", "rand"),
    ("en", "ZMW", "Zambian kwacha", "Zambian kwacha"),
    ("fr", "AOA", "kwanza angolais", "kwanzas angolais"),
    ("fr", "BWP", "pula botswanais", "pulas botswanais"),
    ("fr", "CAD", "dollar canadien", "dollars canadiens"),
    ("fr", "CHF", "franc suisse", "francs suisses"),
    ("fr", "CNY", "yuan chinois", "yuans chinois"),
    ("fr", "EUR", "euro", "euros"),
    ("fr", "GBP", "livre sterling", "livres sterling"),
    ("fr", "GHS", "cédi ghanéen", "cédis ghanéens"),
    ("fr", "INR", "roupie indienne", "roupies indiennes"),
    ("fr", "JPY", "yen japonais", "yens japonais"),
    ("fr", "KES", "shilling kényan", "shillings kényans"),
    ("fr", "MWK", "kwacha malawite", "kwachas malawites"),
    ("fr", "MZN", "metical mozambicain", "meticals mozambicains"),
    ("fr", "NAD", "dollar namibien", "dollars namibiens"),
    ("fr", "NGN", "naira nigérian", "nairas nigérians"),
    (
        "fr",
        "USD",
        "dollar des États-Unis",
        "dollars des États-Unis",
    ),
    ("fr", "ZAR", "rand sud-africain", "rands sud-africains"),
    ("fr", "ZMW", "kwacha zambien", "kwachas zambiens"),
    ("pt", "AOA", "kwanza angolano", "kwanzas angolanos"),
    ("pt", "CHF", "franco suíço", "francos suíços"),
    ("pt", "CNY", "yuan chinês", "yuans chineses"),
    ("pt", "EUR", "euro", "euros"),
    ("pt", "GBP", "libra esterlina", "libras esterlinas"),
    ("pt", "INR", "rúpia indiana", "rúpias indianas"),
    ("pt", "MZN", "metical moçambicano", "meticais moçambicanos"),
    ("pt", "NAD", "dólar namibiano", "dólares namibianos"),
    ("pt", "USD", "dólar americano", "dólares americanos"),
    ("pt", "ZAR", "rand sul-africano", "rands sul-africanos"),
    ("pt", "ZMW", "kwacha zambiano", "kwachas zambianos"),
];

pub(crate) fn every_localised_name() -> Result<Vec<LocalisedName>, CurrencyError> {
    let read = |&(language, code, one, many): &(&str, &str, &str, &str)| {
        Ok(LocalisedName {
            currency: CurrencyId::parse(&format!("iso4217/{code}"))?,
            language: LanguageReference::read(language)?,
            one: one.to_owned(),
            many: many.to_owned(),
        })
    };
    NAMES.iter().map(read).collect()
}

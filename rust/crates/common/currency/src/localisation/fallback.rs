//! What is shown when the wanted name or sign is not on record.

use super::LanguageReference;
use crate::definition::CurrencyDefinition;
use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// The sign that tells the currency apart, or its code.
    pub fn sign_of<'a>(&'a self, one: &'a CurrencyDefinition) -> &'a str {
        self.symbol_of(one.currency())
            .map_or(one.code.as_str(), |held| held.symbol.as_str())
    }

    /// The name in a language: of the country, then of the language, then the name of record. `many` asks for the plural. The name of
    /// record has none, so it is given as it is.
    pub fn name_in<'a>(
        &'a self,
        one: &'a CurrencyDefinition,
        language: &LanguageReference,
        many: bool,
    ) -> &'a str {
        [language.as_str(), language.language()]
            .into_iter()
            .find_map(|wanted| self.held_name(one.currency(), wanted, many))
            .unwrap_or(&one.name)
    }

    fn held_name(&self, currency: &CurrencyId, language: &str, many: bool) -> Option<&str> {
        self.localised_names()
            .iter()
            .find(|name| name.currency == *currency && name.language.as_str() == language)
            .map(|name| if many { &name.many } else { &name.one }.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn a_missing_name_or_sign_falls_back_and_is_never_empty() {
        let name = |code: &str, language: &str, many: bool| {
            let language = LanguageReference::read(language).expect("a language");
            let one = bundled().money(code).expect("a currency");
            bundled().name_in(one, &language, many)
        };
        assert_eq!(name("GBP", "fr-CA", true), "livres sterling");
        assert_eq!(name("MZN", "pt", false), "metical moçambicano");
        // no German names are on record
        assert_eq!(name("ZWG", "de", true), "Zimbabwe Gold");
        let sign = |code: &str| bundled().sign_of(bundled().money(code).expect("a currency"));
        assert_eq!((sign("USD"), sign("KWD")), ("US$", "KWD"));
    }
}

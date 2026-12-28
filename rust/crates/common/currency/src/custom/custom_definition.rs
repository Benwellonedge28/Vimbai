//! A Book's own currency.

use crate::classification::CurrencyClass;
use crate::definition::{CurrencyDefinition, EffectivePeriod};
use crate::identity::{AlphabeticCode, CurrencyDefinitionId, CurrencyId, CurrencyNamespace};
use crate::precision::MinorUnits;
use crate::provenance::SourceReference;
use crate::CurrencyError;

/// A currency in the `book` namespace. It has to say its name and its decimal places; neither is guessed.
pub fn custom_currency(
    code: &str,
    name: &str,
    places: u8,
) -> Result<CurrencyDefinition, CurrencyError> {
    let code = AlphabeticCode::read(code)?;
    let namespace = CurrencyNamespace::new(CurrencyNamespace::BOOK)?;
    let definition = CurrencyDefinition {
        id: CurrencyDefinitionId::new(CurrencyId::new(namespace, code.as_str())?, 1)?,
        code,
        numeric: None,
        name: name.trim().to_owned(),
        class: CurrencyClass::Custom,
        minor_units: MinorUnits::Decimal(places),
        period: EffectivePeriod::NOT_RECORDED,
        source: SourceReference::new("stated by the Book")?,
    };
    definition.check()?;
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_own_currency_has_to_have_a_name() {
        assert!(custom_currency("LETS", " ", 2).is_err());
        let hours = custom_currency("lets", "Village hours", 2).expect("a currency");
        assert_eq!(hours.id.to_string(), "book/LETS@1");
        assert_eq!(hours.places(), Ok(2));
    }
}

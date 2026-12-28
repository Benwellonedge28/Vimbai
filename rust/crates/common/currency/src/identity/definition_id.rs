//! One edition of what is known about a currency.

use std::fmt;

use super::CurrencyId;
use crate::CurrencyError;

/// A currency and the edition of its definition, written `iso4217/USD@1`. A correction makes a new edition.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyDefinitionId {
    currency: CurrencyId,
    edition: u32,
}

impl CurrencyDefinitionId {
    /// Editions count from one.
    pub fn new(currency: CurrencyId, edition: u32) -> Result<Self, CurrencyError> {
        if edition == 0 {
            return Err(CurrencyError::InvalidIdentifier(format!("{currency}@0")));
        }
        Ok(Self { currency, edition })
    }

    pub fn currency(&self) -> &CurrencyId {
        &self.currency
    }

    pub fn edition(&self) -> u32 {
        self.edition
    }
}

impl fmt::Display for CurrencyDefinitionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.currency, self.edition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editions_count_from_one() {
        let dollar = CurrencyId::parse("iso4217/USD").expect("an identity");
        assert!(CurrencyDefinitionId::new(dollar.clone(), 0).is_err());
        let second = CurrencyDefinitionId::new(dollar.clone(), 2).expect("an edition");
        assert_eq!(second.to_string(), "iso4217/USD@2");
        assert_eq!((second.currency(), second.edition()), (&dollar, 2));
    }
}

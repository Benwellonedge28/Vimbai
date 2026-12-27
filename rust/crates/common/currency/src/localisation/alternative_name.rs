//! Other names people use for a currency.

use crate::identity::CurrencyId;
use crate::CurrencyError;

/// It helps to find the currency and is never the name of record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlternativeName {
    pub currency: CurrencyId,
    pub name: String,
}

impl AlternativeName {
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.name.trim().is_empty() {
            let named = format!("another name of {}", self.currency);
            return Err(CurrencyError::InvalidDefinition(named));
        }
        Ok(())
    }
}

const NAMES: &[(&str, &str)] = &[
    ("CNY", "Renminbi"),
    ("CNY", "RMB"),
    ("GBP", "Pound sterling"),
    ("ILS", "NIS"),
    ("TWD", "NTD"),
    ("USD", "United States dollar"),
    ("XAF", "Central African franc"),
    ("XOF", "West African franc"),
    ("ZWG", "ZiG"),
];

pub(crate) fn every_alternative_name() -> Result<Vec<AlternativeName>, CurrencyError> {
    let read = |&(code, name): &(&str, &str)| {
        Ok(AlternativeName {
            currency: CurrencyId::parse(&format!("iso4217/{code}"))?,
            name: name.to_owned(),
        })
    };
    NAMES.iter().map(read).collect()
}

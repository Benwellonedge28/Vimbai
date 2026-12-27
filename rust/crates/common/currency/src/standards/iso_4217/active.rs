//! The currencies in use.

use vimbai_common::iso_currencies::ISO_4217;
use vimbai_common::temporal::CivilDate;

use super::withdrawn;
use crate::classification::CurrencyClass;
use crate::definition::{CurrencyDefinition, EffectivePeriod};
use crate::identity::{
    AlphabeticCode, CurrencyDefinitionId, CurrencyId, CurrencyNamespace, NumericCode,
};
use crate::precision::MinorUnits;
use crate::provenance::SourceReference;
use crate::CurrencyError;

/// A row of one of the tables in this folder.
pub(super) struct Row {
    pub namespace: &'static str,
    pub key: &'static str,
    pub code: &'static str,
    pub numeric: Option<u16>,
    pub name: &'static str,
    pub class: CurrencyClass,
    pub minor_units: MinorUnits,
    pub first: Option<(u16, u8, u8)>,
    pub last: Option<(u16, u8, u8)>,
    pub source: &'static str,
}

pub(super) fn day((year, month, day): (u16, u8, u8)) -> Result<CivilDate, CurrencyError> {
    CivilDate::new(year, month, day)
        .map_err(|_| CurrencyError::InvalidEffectivePeriod(format!("{year}-{month}-{day}")))
}

impl Row {
    pub fn define(&self) -> Result<CurrencyDefinition, CurrencyError> {
        let namespace = CurrencyNamespace::new(self.namespace)?;
        Ok(CurrencyDefinition {
            id: CurrencyDefinitionId::new(CurrencyId::new(namespace, self.key)?, 1)?,
            code: AlphabeticCode::read(self.code)?,
            numeric: self.numeric.map(NumericCode::new).transpose()?,
            name: self.name.to_owned(),
            class: self.class,
            minor_units: self.minor_units,
            period: EffectivePeriod::new(
                self.first.map(day).transpose()?,
                self.last.map(day).transpose()?,
            )?,
            source: SourceReference::new(self.source)?,
        })
    }
}

/// Currencies that came in place of another, with the day they began.
const BEGAN: &[Row] = &[
    Row {
        namespace: CurrencyNamespace::ISO,
        key: "XCG",
        code: "XCG",
        numeric: Some(532),
        name: "Caribbean Guilder",
        class: CurrencyClass::Official,
        minor_units: MinorUnits::Decimal(2),
        first: Some((2025, 3, 31)),
        last: None,
        source: "Centrale Bank van Curaçao en Sint Maarten, introduction of the Caribbean guilder, 31 March 2025",
    },
    Row {
        namespace: CurrencyNamespace::ISO,
        key: "ZWG",
        code: "ZWG",
        numeric: Some(924),
        name: "Zimbabwe Gold",
        class: CurrencyClass::Official,
        minor_units: MinorUnits::Decimal(2),
        first: Some((2024, 4, 5)),
        last: None,
        source: "Zimbabwe, Statutory Instrument 60 of 2024",
    },
];

/// The table in Common, less the currencies that have ended since it was written, and the ones above.
pub(super) fn in_use() -> Result<Vec<CurrencyDefinition>, CurrencyError> {
    let mut all = BEGAN
        .iter()
        .map(Row::define)
        .collect::<Result<Vec<_>, _>>()?;
    for one in ISO_4217 {
        let told_elsewhere =
            withdrawn::has(one.code) || BEGAN.iter().any(|began| began.code == one.code);
        if told_elsewhere {
            continue;
        }
        let places = u8::try_from(one.minor_units)
            .map_err(|_| CurrencyError::UnknownPrecision(one.code.to_owned()))?;
        let row = Row {
            namespace: CurrencyNamespace::ISO,
            key: one.code,
            code: one.code,
            numeric: None,
            name: one.name,
            class: CurrencyClass::Official,
            minor_units: MinorUnits::Decimal(places),
            first: None,
            last: None,
            source: "Vimbai's own table, crates/common/src/iso_currencies.rs",
        };
        all.push(row.define()?);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn no_currency_vimbai_knew_is_lost_and_none_changed_its_places() {
        for old in ISO_4217 {
            let now = bundled().money(old.code).expect(old.code);
            assert_eq!(now.places(), Ok(old.minor_units), "{}", old.code);
            assert_eq!(now.name, old.name);
        }
    }
}

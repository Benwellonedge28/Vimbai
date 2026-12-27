//! Codes for something other than ordinary money, from section 7.3 of the design.

use super::active::Row;
use crate::classification::CurrencyClass::{self, AccountingUnit, PreciousMetal, Reserved};
use crate::definition::CurrencyDefinition;
use crate::identity::CurrencyNamespace;
use crate::precision::MinorUnits::{self, Decimal, NotApplicable};
use crate::CurrencyError;

const SET_ASIDE: &[(&str, u16, &str, CurrencyClass, MinorUnits)] = &[
    ("CLF", 990, "Unidad de Fomento", AccountingUnit, Decimal(4)),
    ("XAG", 961, "Silver", PreciousMetal, NotApplicable),
    ("XAU", 959, "Gold", PreciousMetal, NotApplicable),
    (
        "XDR",
        960,
        "Special Drawing Right",
        AccountingUnit,
        NotApplicable,
    ),
    ("XPD", 964, "Palladium", PreciousMetal, NotApplicable),
    ("XPT", 962, "Platinum", PreciousMetal, NotApplicable),
    ("XTS", 963, "Code for testing", Reserved, NotApplicable),
    ("XXX", 999, "No currency", Reserved, NotApplicable),
];

pub(super) fn set_aside() -> Result<Vec<CurrencyDefinition>, CurrencyError> {
    SET_ASIDE
        .iter()
        .map(|&(code, numeric, name, class, minor_units)| {
            Row {
                namespace: CurrencyNamespace::ISO,
                key: code,
                code,
                numeric: Some(numeric),
                name,
                class,
                minor_units,
                first: None,
                last: None,
                source: "ISO 4217, codes for funds, metals and special purposes",
            }
            .define()
        })
        .collect()
}

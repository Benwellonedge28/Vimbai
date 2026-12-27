//! Currencies that have ended, and the laws that ended them.
//!
//! This is not every currency that ever ended. A code that is not here is unknown, which does not prove that it never existed.

use super::active::{day, Row};
use crate::classification::CurrencyClass::Official;
use crate::definition::CurrencyDefinition;
use crate::identity::{CurrencyId, CurrencyNamespace};
use crate::precision::MinorUnits::Decimal;
use crate::provenance::SourceReference;
use crate::redenomination::{Redenomination, RedenominationRatio};
use crate::CurrencyError;

const HISTORICAL: &str = CurrencyNamespace::HISTORICAL;

/// The last day is the last day it was the money of the country, not the last day it could be handed in.
const ENDED: &[Row] = &[
    Row {
        namespace: HISTORICAL,
        key: "ANG",
        code: "ANG",
        numeric: Some(532),
        name: "Netherlands Antillean Guilder",
        class: Official,
        minor_units: Decimal(2),
        first: None,
        last: Some((2025, 6, 30)),
        source: "Centrale Bank van Curaçao en Sint Maarten, introduction of the Caribbean guilder, 31 March 2025",
    },
    Row {
        namespace: HISTORICAL,
        key: "BGN",
        code: "BGN",
        numeric: Some(975),
        name: "Bulgarian Lev",
        class: Official,
        minor_units: Decimal(2),
        first: None,
        last: Some((2026, 1, 31)),
        source: "Council Regulation (EU) 2025/1409; European Central Bank, changeover in Bulgaria",
    },
    Row {
        namespace: HISTORICAL,
        key: "ZWD",
        code: "ZWD",
        numeric: Some(716),
        name: "Zimbabwe Dollar (first)",
        class: Official,
        minor_units: Decimal(2),
        first: None,
        last: Some((2006, 7, 31)),
        source: "Reserve Bank of Zimbabwe, redenomination of 1 August 2006",
    },
    Row {
        namespace: HISTORICAL,
        key: "ZWN",
        code: "ZWN",
        numeric: Some(942),
        name: "Zimbabwe Dollar (second)",
        class: Official,
        minor_units: Decimal(2),
        first: Some((2006, 8, 1)),
        last: Some((2008, 7, 31)),
        source: "Reserve Bank of Zimbabwe, redenominations of 1 August 2006 and 1 August 2008",
    },
    Row {
        namespace: HISTORICAL,
        key: "ZWR",
        code: "ZWR",
        numeric: Some(935),
        name: "Zimbabwe Dollar (third)",
        class: Official,
        minor_units: Decimal(2),
        first: Some((2008, 8, 1)),
        last: Some((2009, 2, 1)),
        source: "Reserve Bank of Zimbabwe, redenominations of 1 August 2008 and 2 February 2009",
    },
    Row {
        namespace: HISTORICAL,
        key: "ZWL.2009",
        code: "ZWL",
        numeric: Some(932),
        name: "Zimbabwe Dollar (fourth)",
        class: Official,
        minor_units: Decimal(2),
        first: Some((2009, 2, 2)),
        last: Some((2009, 4, 12)),
        source: "Reserve Bank of Zimbabwe, redenomination of 2 February 2009; given up on 12 April 2009",
    },
    Row {
        namespace: HISTORICAL,
        key: "ZWL.2019",
        code: "ZWL",
        numeric: Some(932),
        name: "Zimbabwean Dollar",
        class: Official,
        minor_units: Decimal(2),
        first: Some((2019, 2, 22)),
        last: Some((2024, 4, 4)),
        source: "Zimbabwe, Statutory Instruments 33 of 2019 and 60 of 2024",
    },
];

/// From, to, how many old units made one new unit, the first day of the new money, and the source.
type Change = (
    &'static str,
    &'static str,
    &'static str,
    (u16, u8, u8),
    &'static str,
);

const CHANGES: &[Change] = &[
    (
        "historical/ANG",
        "iso4217/XCG",
        "1",
        (2025, 3, 31),
        "Centrale Bank van Curaçao en Sint Maarten, introduction of the Caribbean guilder, 31 March 2025",
    ),
    (
        "historical/BGN",
        "iso4217/EUR",
        "1.95583",
        (2026, 1, 1),
        "Council Regulation (EU) 2025/1409",
    ),
    (
        "historical/ZWD",
        "historical/ZWN",
        "1000",
        (2006, 8, 1),
        "Reserve Bank of Zimbabwe, redenomination of 1 August 2006",
    ),
    (
        "historical/ZWN",
        "historical/ZWR",
        "10000000000",
        (2008, 8, 1),
        "Reserve Bank of Zimbabwe, redenomination of 1 August 2008",
    ),
    (
        "historical/ZWR",
        "historical/ZWL.2009",
        "1000000000000",
        (2009, 2, 2),
        "Reserve Bank of Zimbabwe, redenomination of 2 February 2009",
    ),
    (
        "historical/ZWL.2019",
        "iso4217/ZWG",
        "2498.7242",
        (2024, 4, 5),
        "Zimbabwe, Statutory Instrument 60 of 2024",
    ),
];

pub(super) fn has(code: &str) -> bool {
    ENDED.iter().any(|row| row.code == code)
}

pub(super) fn ended() -> Result<Vec<CurrencyDefinition>, CurrencyError> {
    ENDED.iter().map(Row::define).collect()
}

pub(super) fn changes() -> Result<Vec<Redenomination>, CurrencyError> {
    CHANGES
        .iter()
        .map(|&(from, to, old_units, effective, source)| {
            Redenomination::new(
                CurrencyId::parse(from)?,
                CurrencyId::parse(to)?,
                RedenominationRatio::old_units_for_one(old_units)?,
                day(effective)?,
                SourceReference::new(source)?,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn the_lev_became_the_euro_and_both_were_money_for_a_month() {
        let lev = CurrencyId::parse("historical/BGN").expect("an identity");
        let change = bundled().successor(&lev).expect("the change");
        assert_eq!(change.ratio().old_units().to_every_place(), "1.95583");
        let first = change.effective();
        let of = |id: &CurrencyId| bundled().by_identity(id).expect("a currency").period;
        assert!(of(&lev).includes(first) && of(change.to()).includes(first));
        assert!(!of(&lev).includes(first.plus_days(31).expect("a day")));
    }
}

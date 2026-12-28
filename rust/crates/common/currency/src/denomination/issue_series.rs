//! Vimbai's own table of notes and coins, series by series.

use vimbai_common::Money;

use super::{Denomination, DenominationKind};
use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::standards::iso_4217::day;
use crate::CurrencyError;
use DenominationKind::{Banknote, Coin};

type Day = Option<(u16, u8, u8)>;

struct Row {
    currency: &'static str,
    kind: DenominationKind,
    faces: &'static str,
    series: &'static str,
    first: Day,
    last: Day,
    last_issued: Day,
    source: &'static str,
}

const fn row(
    currency: &'static str,
    kind: DenominationKind,
    faces: &'static str,
    source: &'static str,
) -> Row {
    Row {
        currency,
        kind,
        faces,
        series: "",
        first: None,
        last: None,
        last_issued: None,
        source,
    }
}

const ROWS: &[Row] = &[
    Row {
        first: Some((2024, 4, 30)),
        ..row(
            "iso4217/ZWG",
            Banknote,
            "10 20",
            "Reserve Bank of Zimbabwe, notes of 30 April 2024",
        )
    },
    Row {
        first: Some((2026, 4, 7)),
        ..row(
            "iso4217/ZWG",
            Banknote,
            "50",
            "Zimbabwe, Statutory Instrument 37 of 2026; first notes on 7 April 2026",
        )
    },
    Row {
        first: Some((2024, 4, 30)),
        ..row(
            "iso4217/ZWG",
            Coin,
            "1 2 5",
            "Reserve Bank of Zimbabwe, coins of 30 April 2024",
        )
    },
    row(
        "iso4217/USD",
        Banknote,
        "1 2 5 10 20 50 100",
        "Board of Governors of the Federal Reserve System, United States currency",
    ),
    row(
        "iso4217/USD",
        Coin,
        "0.01 0.05 0.10 0.25 0.50 1",
        "United States Mint, circulating coins",
    ),
    row(
        "iso4217/ZAR",
        Banknote,
        "10 20 50 100 200",
        "South African Reserve Bank, banknotes",
    ),
    row(
        "iso4217/ZAR",
        Coin,
        "0.05 0.10 0.20 0.50 1 2 5",
        "South African Reserve Bank, coins",
    ),
    row(
        "iso4217/BWP",
        Banknote,
        "10 20 50 100 200",
        "Bank of Botswana, notes and coins",
    ),
    row(
        "iso4217/BWP",
        Coin,
        "0.05 0.10 0.25 0.50 1 2 5",
        "Bank of Botswana, notes and coins",
    ),
    Row {
        series: "2012",
        last: Some((2026, 3, 31)),
        last_issued: Some((2025, 3, 30)),
        ..row(
            "iso4217/ZMW",
            Banknote,
            "2 5 10 20 50 100",
            "Bank of Zambia, change of notes from 31 March 2025 to 31 March 2026",
        )
    },
    Row {
        series: "2025",
        first: Some((2025, 3, 31)),
        ..row(
            "iso4217/ZMW",
            Banknote,
            "10 20 50 100 200 500",
            "Bank of Zambia, currency family of 31 March 2025",
        )
    },
    Row {
        series: "2025",
        first: Some((2025, 3, 31)),
        ..row(
            "iso4217/ZMW",
            Coin,
            "0.05 0.10 0.50 1 2 5",
            "Bank of Zambia, currency family of 31 March 2025",
        )
    },
    row(
        "iso4217/EUR",
        Banknote,
        "5 10 20 50 100 200",
        "European Central Bank, banknotes",
    ),
    Row {
        last_issued: Some((2019, 4, 26)),
        ..row(
            "iso4217/EUR",
            Banknote,
            "500",
            "European Central Bank, end of the issue of the 500 euro note",
        )
    },
    row(
        "iso4217/EUR",
        Coin,
        "0.01 0.02 0.05 0.10 0.20 0.50 1 2",
        "European Central Bank, coins",
    ),
    row(
        "iso4217/GBP",
        Banknote,
        "5 10 20 50",
        "Bank of England, banknotes",
    ),
    row(
        "iso4217/GBP",
        Coin,
        "0.01 0.02 0.05 0.10 0.20 0.50 1 2",
        "The Royal Mint, circulating coins",
    ),
];

pub(crate) fn every_denomination() -> Result<Vec<Denomination>, CurrencyError> {
    let mut all = Vec::new();
    for row in ROWS {
        let accepted = EffectivePeriod::new(
            row.first.map(day).transpose()?,
            row.last.map(day).transpose()?,
        )?;
        for face in row.faces.split(' ') {
            all.push(Denomination {
                currency: CurrencyId::parse(row.currency)?,
                kind: row.kind,
                face: Money::parse(face)
                    .map_err(|_| CurrencyError::InvalidDenomination(face.to_owned()))?,
                series: row.series.to_owned(),
                accepted,
                last_issued: row.last_issued.map(day).transpose()?,
                source: SourceReference::new(row.source)?,
            });
        }
    }
    Ok(all)
}

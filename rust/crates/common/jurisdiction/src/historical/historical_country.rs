//! The changes of country the owner's users meet, and a few others whose dates are certain.
//!
//! This is not a history of every border. Southern Rhodesia is recorded as ISO 3166-3 lists it; the names Rhodesia and Zimbabwe
//! Rhodesia, and who recognised which, are claims of their own that are not recorded here.

use vimbai_common::temporal::CivilDate;

use crate::countries::place;
use crate::definition::JurisdictionDefinition;
use crate::provenance::SourceReference;
use crate::relationships::{Relationship, RelationshipKind};
use crate::temporal::EffectivePeriod;
use crate::JurisdictionError;

fn day(year: u16, month: u8, day: u8) -> Result<CivilDate, JurisdictionError> {
    CivilDate::new(year, month, day)
        .map_err(|error| JurisdictionError::Definition(error.to_string()))
}

fn until(end: CivilDate) -> Result<EffectivePeriod, JurisdictionError> {
    EffectivePeriod::new(None, Some(end))
}

fn since(start: CivilDate) -> Result<EffectivePeriod, JurisdictionError> {
    EffectivePeriod::new(Some(start), None)
}

const ZIMBABWE: &str =
    "Zimbabwe, independence on 18 April 1980; ISO 3166-3 lists Southern Rhodesia under RHZW";
const ANTILLES: &str =
    "Dissolution of the Netherlands Antilles on 10 October 2010; ISO 3166-3 lists it under ANHH";
const ESWATINI: &str = "Kingdom of Eswatini, change of name announced on 19 April 2018";
const SOUTH_SUDAN: &str = "Republic of South Sudan, independence on 9 July 2011";

/// Each place whose beginning, end or earlier name is recorded.
pub(crate) fn every_historical_place() -> Result<Vec<JurisdictionDefinition>, JurisdictionError> {
    let source = SourceReference::new;
    let independence = day(1980, 4, 18)?;
    let dissolved = day(2010, 10, 10)?;
    let renamed = day(2018, 4, 19)?;
    let south_sudan = day(2011, 7, 9)?;
    let always = EffectivePeriod::ALWAYS;
    Ok(vec![
        place(
            "RH",
            &[("Southern Rhodesia", until(independence)?)],
            until(independence)?,
            source(ZIMBABWE)?,
        )?,
        place(
            "ZW",
            &[("Zimbabwe", since(independence)?)],
            since(independence)?,
            source(ZIMBABWE)?,
        )?,
        place(
            "AN",
            &[("Netherlands Antilles", until(dissolved)?)],
            until(dissolved)?,
            source(ANTILLES)?,
        )?,
        place(
            "CW",
            &[("Curaçao", since(dissolved)?)],
            since(dissolved)?,
            source(ANTILLES)?,
        )?,
        place(
            "SX",
            &[("Sint Maarten", since(dissolved)?)],
            since(dissolved)?,
            source(ANTILLES)?,
        )?,
        place(
            "BQ",
            &[("Bonaire, Sint Eustatius and Saba", since(dissolved)?)],
            since(dissolved)?,
            source(ANTILLES)?,
        )?,
        place(
            "SZ",
            &[
                ("Swaziland", until(renamed)?),
                ("Eswatini", since(renamed)?),
            ],
            always,
            source(ESWATINI)?,
        )?,
        place(
            "SS",
            &[("South Sudan", since(south_sudan)?)],
            since(south_sudan)?,
            source(SOUTH_SUDAN)?,
        )?,
    ])
}

/// Which place took over from which, and from when.
pub(crate) fn every_succession() -> Result<Vec<Relationship>, JurisdictionError> {
    let follows = |later: &str, earlier: &str, from: CivilDate, why: &str| {
        Relationship::new(
            crate::countries::place_of_code(later)?,
            RelationshipKind::Succeeds,
            crate::countries::place_of_code(earlier)?,
            since(from)?,
            SourceReference::new(why)?,
        )
    };
    let dissolved = day(2010, 10, 10)?;
    Ok(vec![
        follows("ZW", "RH", day(1980, 4, 18)?, ZIMBABWE)?,
        follows("CW", "AN", dissolved, ANTILLES)?,
        follows("SX", "AN", dissolved, ANTILLES)?,
        follows("BQ", "AN", dissolved, ANTILLES)?,
    ])
}

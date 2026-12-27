//! The unions that come with the program.

use super::{Membership, MonetaryUnion};
use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::jurisdiction::JurisdictionReference;
use crate::provenance::SourceReference;
use crate::standards::iso_4217::day;
use crate::CurrencyError;

/// The members that joined on a day, or `None` when the day is not recorded here.
type Joined = (Option<(u16, u8, u8)>, &'static str);

struct Row {
    name: &'static str,
    currency: &'static str,
    joined: &'static [Joined],
    source: &'static str,
}

const UNIONS: &[Row] = &[
    Row {
        name: "Euro area",
        currency: "iso4217/EUR",
        joined: &[
            (Some((1999, 1, 1)), "AT BE DE ES FI FR IE IT LU NL PT"),
            (Some((2001, 1, 1)), "GR"),
            (Some((2007, 1, 1)), "SI"),
            (Some((2008, 1, 1)), "CY MT"),
            (Some((2009, 1, 1)), "SK"),
            (Some((2011, 1, 1)), "EE"),
            (Some((2014, 1, 1)), "LV"),
            (Some((2015, 1, 1)), "LT"),
            (Some((2023, 1, 1)), "HR"),
            (Some((2026, 1, 1)), "BG"),
        ],
        source: "European Central Bank, countries of the euro area",
    },
    Row {
        name: "West African Economic and Monetary Union",
        currency: "iso4217/XOF",
        joined: &[
            (None, "BF BJ CI NE SN TG"),
            (Some((1984, 6, 1)), "ML"),
            (Some((1997, 5, 2)), "GW"),
        ],
        source: "Banque Centrale des États de l'Afrique de l'Ouest, member states",
    },
    Row {
        name: "Economic and Monetary Community of Central Africa",
        currency: "iso4217/XAF",
        joined: &[(None, "CF CG CM GA GQ TD")],
        source: "Banque des États de l'Afrique Centrale, member states",
    },
    Row {
        name: "Eastern Caribbean Currency Union",
        currency: "iso4217/XCD",
        joined: &[(None, "AG AI DM GD KN LC MS VC")],
        source: "Eastern Caribbean Central Bank, member governments",
    },
];

pub(crate) fn every_union() -> Result<Vec<MonetaryUnion>, CurrencyError> {
    UNIONS
        .iter()
        .map(|row| {
            let mut members = Vec::new();
            for (since, places) in row.joined {
                let period = EffectivePeriod::new(since.map(day).transpose()?, None)?;
                for place in places.split(' ') {
                    let place = JurisdictionReference::read(place)?;
                    members.push(Membership { place, period });
                }
            }
            MonetaryUnion::new(
                row.name,
                CurrencyId::parse(row.currency)?,
                members,
                SourceReference::new(row.source)?,
            )
        })
        .collect()
}

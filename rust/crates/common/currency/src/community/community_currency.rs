//! A community's money as a definition.

use std::num::NonZeroU32;

use super::CommunityReference;
use crate::classification::CurrencyClass;
use crate::definition::{CurrencyDefinition, EffectivePeriod};
use crate::identity::{AlphabeticCode, CurrencyDefinitionId, CurrencyId, CurrencyNamespace};
use crate::precision::MinorUnits;
use crate::provenance::SourceReference;
use crate::CurrencyError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommunityKind {
    /// Used in one town or area.
    Local,
    /// Used beside official money by people with a shared purpose.
    Complementary,
    /// It comes into being when one member owes another.
    MutualCredit,
    /// One unit is so many minutes of work. This says nothing about what the work is worth in other money.
    TimeBased { minutes: NonZeroU32 },
    /// Kept by a cooperative for its members.
    Cooperative,
    /// Kept by one organisation.
    Private,
}

impl CommunityKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Complementary => "complementary",
            Self::MutualCredit => "mutual_credit",
            Self::TimeBased { .. } => "time_based",
            Self::Cooperative => "cooperative",
            Self::Private => "private",
        }
    }
}

/// It has to say its name and its decimal places; neither is guessed. Two groups may use one code and still have two currencies.
pub fn community_currency(
    community: &CommunityReference,
    code: &str,
    name: &str,
    places: u8,
) -> Result<CurrencyDefinition, CurrencyError> {
    let code = AlphabeticCode::read(code)?;
    let namespace = CurrencyNamespace::new(CurrencyNamespace::COMMUNITY)?;
    let id = CurrencyId::new(namespace, &format!("{community}.{code}"))?;
    let definition = CurrencyDefinition {
        id: CurrencyDefinitionId::new(id, 1)?,
        code,
        numeric: None,
        name: name.trim().to_owned(),
        class: CurrencyClass::Community,
        minor_units: MinorUnits::Decimal(places),
        period: EffectivePeriod::NOT_RECORDED,
        source: SourceReference::new("stated by the community")?,
    };
    definition.check()?;
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_groups_with_one_code_have_two_currencies() {
        let of = |group: &str| {
            let group = CommunityReference::read(group).expect("a group");
            community_currency(&group, "hours", "Hours", 2).expect("a currency")
        };
        let one = of("Harare  Traders");
        assert_eq!(one.currency().to_string(), "community/harare-traders.HOURS");
        assert_ne!(one.currency(), of("Mutare Traders").currency());
        assert_eq!(one.currency(), of("harare-traders").currency());
        for wrong in ["", "-", "a/b", "café"] {
            assert!(CommunityReference::read(wrong).is_err(), "{wrong}");
        }
    }
}

//! The five tiers, as their own values. Business and Nonprofit are not launch profiles and are not read as one.

use crate::foundation::book_type::BookTypeId;
use crate::types::compatibility::LEGACY_TIERS;

/// A tier value as stored, kept whether or not it is one of the five.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegacyTier {
    Known(&'static str),
    /// Something else was written; kept exactly so it can be written back.
    Other(String),
}

pub fn read(stored: &str) -> LegacyTier {
    LEGACY_TIERS
        .iter()
        .copied()
        .find(|one| *one == stored)
        .map(LegacyTier::Known)
        .unwrap_or_else(|| LegacyTier::Other(stored.to_owned()))
}

/// The value to write back: exactly what was read.
pub fn write(tier: &LegacyTier) -> String {
    match tier {
        LegacyTier::Known(one) => (*one).to_owned(),
        LegacyTier::Other(one) => one.clone(),
    }
}

/// Whether a tier is itself one of the launch profiles. None is: each is a tier.
pub fn is_launch_profile(_tier: &LegacyTier, _profile: BookTypeId) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn business_and_nonprofit_stay_tiers_and_odd_values_round_trip() {
        for tier in ["business", "nonprofit"] {
            let read = read(tier);
            assert!(BookTypeId::ALL
                .iter()
                .all(|one| !is_launch_profile(&read, *one)));
            assert_eq!(write(&read), tier);
        }
        assert_eq!(write(&read("Co-op ")), "Co-op ");
    }
}

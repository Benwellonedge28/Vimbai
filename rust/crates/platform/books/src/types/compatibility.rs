//! The five tiers Books were opened with before profiles existed, and how each relates to a profile. A tier is kept as
//! written; it becomes a profile only through a mapping someone approved, and Business never silently becomes Company.

use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;

/// The tiers older Books carry.
pub const LEGACY_TIERS: [&str; 5] = ["personal", "household", "group", "business", "nonprofit"];

/// The profiles a legacy tier could be mapped to. More than one means a person has to choose.
pub fn candidates(tier: &str) -> Result<Vec<BookTypeId>, BookError> {
    Ok(match tier {
        "personal" => vec![BookTypeId::Personal],
        "household" => vec![BookTypeId::Household],
        "group" | "nonprofit" => vec![BookTypeId::Community],
        // a business may be a side hustle, a sole trader or a company: nothing in the tier says which
        "business" => vec![
            BookTypeId::Hustle,
            BookTypeId::SoleTrader,
            BookTypeId::Company,
        ],
        other => {
            return Err(BookError::ProfileUnknown(format!(
                "{other} is not a tier Books were ever opened with."
            )))
        }
    })
}

/// The profile a tier maps to when someone approved the mapping, checked against the tier's candidates.
pub fn approved(tier: &str, chosen: BookTypeId) -> Result<BookTypeId, BookError> {
    if candidates(tier)?.contains(&chosen) {
        Ok(chosen)
    } else {
        Err(BookError::LegacyMappingAmbiguous(format!(
            "A {tier} Book cannot become {chosen}; choose one of the types a {tier} Book can be."
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn business_is_never_one_profile_on_its_own_and_a_mapping_must_be_a_candidate() {
        assert_eq!(candidates("business").unwrap().len(), 3);
        assert_eq!(
            approved("business", BookTypeId::Company).unwrap(),
            BookTypeId::Company
        );
        assert!(approved("personal", BookTypeId::Company).is_err());
        assert!(candidates("charity").is_err());
        for tier in LEGACY_TIERS {
            assert!(!candidates(tier).unwrap().is_empty());
        }
    }
}

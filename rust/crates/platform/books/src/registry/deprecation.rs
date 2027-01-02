//! A legacy tier that is no longer offered for new Books stays readable on the Books that carry it. It is never rewritten
//! into a profile on its own: a retired Business tier is shown as Business, not as Company.

use crate::types::compatibility::LEGACY_TIERS;

/// How a legacy tier is shown on a Book that still carries it.
pub fn shown_as(tier: &str) -> Option<&'static str> {
    LEGACY_TIERS
        .iter()
        .copied()
        .find(|one| *one == tier)
        .map(|one| match one {
            "personal" => "Personal (older Book)",
            "household" => "Household (older Book)",
            "group" => "Group (older Book)",
            "business" => "Business (older Book)",
            _ => "Nonprofit (older Book)",
        })
}

/// Whether an app may still open a new Book by a legacy tier alone. An older app may: the Book it opens keeps the tier
/// and is unresolved until its profile is named, so the app keeps working and nothing is guessed.
pub fn accepted_from_older_apps(tier: &str) -> bool {
    LEGACY_TIERS.contains(&tier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retired_tier_is_read_as_itself() {
        assert_eq!(shown_as("business"), Some("Business (older Book)"));
        assert_eq!(shown_as("company"), None);
        assert!(accepted_from_older_apps("business"));
        assert!(!accepted_from_older_apps("company"));
    }
}

//! What kind of Book it is: one of the six launch profiles, at an edition, kept apart from the tier an older Book was
//! opened with. An omitted or unknown type is unresolved; nothing turns it into Personal.

use std::fmt;

use crate::errors::BookError;

/// The six launch profiles. Their ids are stable and distinct, and are not their names in any language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BookTypeId {
    Personal,
    Household,
    Community,
    Hustle,
    SoleTrader,
    Company,
}

impl BookTypeId {
    /// Every launch profile, in a fixed order.
    pub const ALL: [BookTypeId; 6] = [
        BookTypeId::Personal,
        BookTypeId::Household,
        BookTypeId::Community,
        BookTypeId::Hustle,
        BookTypeId::SoleTrader,
        BookTypeId::Company,
    ];

    /// The stable id written on records and the wire.
    pub fn id(self) -> &'static str {
        match self {
            BookTypeId::Personal => "vimbai.book.personal",
            BookTypeId::Household => "vimbai.book.household",
            BookTypeId::Community => "vimbai.book.community",
            BookTypeId::Hustle => "vimbai.book.hustle",
            BookTypeId::SoleTrader => "vimbai.book.sole_trader",
            BookTypeId::Company => "vimbai.book.company",
        }
    }

    /// The profile a stable id names, or an unknown-profile refusal.
    pub fn parse(id: &str) -> Result<Self, BookError> {
        BookTypeId::ALL
            .into_iter()
            .find(|one| one.id() == id)
            .ok_or_else(|| {
                BookError::ProfileUnknown(format!("{id} is not a Book type this engine knows."))
            })
    }
}

impl fmt::Display for BookTypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// A Book's type as known: a profile at an edition, or unresolved with whatever the Book was opened with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Classification {
    Resolved {
        profile: BookTypeId,
        edition: u32,
    },
    /// No approved profile: the legacy tier, if any, is kept exactly as written.
    Unresolved {
        legacy_tier: Option<String>,
    },
}

impl Classification {
    /// The profile, when resolved. An unresolved Book answers none, never a default.
    pub fn profile(&self) -> Option<BookTypeId> {
        match self {
            Classification::Resolved { profile, .. } => Some(*profile),
            Classification::Unresolved { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_profiles_have_distinct_ids_and_an_unresolved_book_is_not_personal() {
        let ids: std::collections::BTreeSet<&str> =
            BookTypeId::ALL.iter().map(|one| one.id()).collect();
        assert_eq!(ids.len(), 6);
        for one in BookTypeId::ALL {
            assert_eq!(BookTypeId::parse(one.id()).unwrap(), one);
        }
        assert!(matches!(
            BookTypeId::parse("Personal"),
            Err(BookError::ProfileUnknown(_))
        ));
        let unknown = Classification::Unresolved {
            legacy_tier: Some("group".into()),
        };
        assert_eq!(unknown.profile(), None);
    }
}

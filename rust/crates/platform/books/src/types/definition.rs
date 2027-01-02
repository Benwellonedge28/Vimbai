//! The definitions of the six launch profiles: stable id, current edition and whether the Book keeps a business's
//! accounts. What each profile offers is data the capability engine reads, not a branch here.

use crate::foundation::book_type::BookTypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub profile: BookTypeId,
    /// The current edition of the profile's definition.
    pub edition: u32,
    /// Whether the Book records a trade (it keeps sales, customers and suppliers), as opposed to a person's or a
    /// household's money.
    pub trading: bool,
    /// Whether more than one person is expected to keep it.
    pub shared: bool,
}

/// Every launch definition, one per profile.
pub fn all() -> Vec<Definition> {
    BookTypeId::ALL.into_iter().map(of).collect()
}

/// The definition of one profile.
pub fn of(profile: BookTypeId) -> Definition {
    let (trading, shared) = match profile {
        BookTypeId::Personal => (false, false),
        BookTypeId::Household => (false, true),
        BookTypeId::Community => (false, true),
        BookTypeId::Hustle => (true, false),
        BookTypeId::SoleTrader => (true, false),
        BookTypeId::Company => (true, true),
    };
    Definition {
        profile,
        edition: 1,
        trading,
        shared,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_are_declared_once_with_distinct_ids() {
        let defined = all();
        assert_eq!(defined.len(), 6);
        let ids: std::collections::BTreeSet<&str> =
            defined.iter().map(|one| one.profile.id()).collect();
        assert_eq!(ids.len(), 6);
        assert!(defined.iter().all(|one| one.edition >= 1));
    }
}

//! One person may own a side hustle and a sole trader's Book at once. They are two Books with two ids, whatever they
//! share: an owner never makes two Books one.

use crate::foundation::book_type::BookTypeId;
use crate::foundation::identity::BookId;

/// A Book's place among its owner's Books.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedBook {
    pub owner: String,
    pub profile: BookTypeId,
    pub id: BookId,
}

/// Whether a set of an owner's Books keeps every Book apart: no id used twice, whatever the profiles.
pub fn kept_apart(books: &[OwnedBook]) -> bool {
    let ids: std::collections::BTreeSet<&BookId> = books.iter().map(|one| &one.id).collect();
    ids.len() == books.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hustle_and_a_sole_traders_book_may_share_an_owner_but_not_an_id() {
        let hustle = OwnedBook {
            owner: "rudo".into(),
            profile: BookTypeId::Hustle,
            id: BookId::parse("a").unwrap(),
        };
        let trade = OwnedBook {
            owner: "rudo".into(),
            profile: BookTypeId::SoleTrader,
            id: BookId::parse("b").unwrap(),
        };
        assert!(kept_apart(&[hustle.clone(), trade.clone()]));
        let clash = OwnedBook {
            id: hustle.id.clone(),
            ..trade
        };
        assert!(!kept_apart(&[hustle, clash]));
    }
}

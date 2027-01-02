//! Which institution a Book belongs to and who its members are now, as Tenancy says. Editing a Book's description
//! cannot move it to another institution, and archived membership never makes anyone a writer, a syncing device or
//! someone who posts.

use super::Outcome;
use crate::foundation::book_type::Classification;
use crate::foundation::identity::BookId;

/// Tenancy's current answer for one person and one Book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Membership {
    pub book: BookId,
    pub institution: Option<String>,
    pub user: String,
    pub role: String,
    pub archived: bool,
}

pub trait TenancyProvider {
    fn membership(&self, book: &BookId, user: &str) -> Outcome<Membership>;
}

/// Whether a person may write, sync or post in a Book: only as a current member with a writing role. The Book's type
/// plays no part, whatever it is, and an unresolved Book is not treated as any profile.
pub fn may_act<P: TenancyProvider + ?Sized>(
    provider: &P,
    book: &BookId,
    user: &str,
    _type: &Classification,
) -> bool {
    matches!(
        provider.membership(book, user).qualified(),
        Some(member) if !member.archived && &member.book == book && matches!(member.role.as_str(), "owner" | "admin" | "editor")
    )
}

/// The institution, from Tenancy only. A description that names another one changes nothing.
pub fn institution_of(membership: &Membership, _described_as: Option<&str>) -> Option<String> {
    membership.institution.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;

    struct Is(bool);
    impl TenancyProvider for Is {
        fn membership(&self, book: &BookId, user: &str) -> Outcome<Membership> {
            Outcome::Qualified(Membership {
                book: book.clone(),
                institution: Some("coop".into()),
                user: user.into(),
                role: "owner".into(),
                archived: self.0,
            })
        }
    }

    #[test]
    fn archived_membership_acts_in_no_profile() {
        let book = BookId::parse("b").unwrap();
        for profile in BookTypeId::ALL {
            let kind = Classification::Resolved {
                profile,
                edition: 1,
            };
            assert!(may_act(&Is(false), &book, "u", &kind));
            assert!(!may_act(&Is(true), &book, "u", &kind));
        }
        let member = Is(false)
            .membership(&book, "u")
            .qualified()
            .cloned()
            .unwrap();
        assert_eq!(
            institution_of(&member, Some("another")),
            Some("coop".into())
        );
    }
}

//! That a Book belongs to an organisation is a stated fact with its evidence, never read from the Book's name.

use crate::foundation::evidence::EvidenceRef;
use crate::foundation::identifiers::{BookId, OrganisationId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Membership {
    pub book: BookId,
    pub organisation: OrganisationId,
    pub evidence: EvidenceRef,
}

/// The organisation a Book belongs to, only from stated memberships.
pub fn organisation_of<'a>(
    book: &BookId,
    memberships: &'a [Membership],
) -> Option<&'a OrganisationId> {
    memberships
        .iter()
        .find(|one| &one.book == book)
        .map(|one| &one.organisation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::scope::LedgerScope;
    use crate::foundation::versions::StateEdition;

    #[test]
    fn membership_comes_from_a_stated_fact_and_not_from_a_name() {
        let book = BookId::new("acme-payroll").unwrap();
        assert_eq!(organisation_of(&book, &[]), None);
        let stated = Membership {
            book: book.clone(),
            organisation: OrganisationId::new("o-1").unwrap(),
            evidence: EvidenceRef {
                owner: "books".into(),
                scope: LedgerScope::book(book.clone()),
                target_edition: StateEdition(1),
                asserts: "member".into(),
                reference: "m-1".into(),
            },
        };
        assert_eq!(
            organisation_of(&book, &[stated]).map(OrganisationId::as_str),
            Some("o-1")
        );
    }
}

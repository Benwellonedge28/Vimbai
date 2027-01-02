//! An entry's organisation, when it has one, is the organisation its Book belongs to. Two organisations with the same name are two.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

pub fn check_organisation(book: &LedgerScope, claimed: &LedgerScope) -> Result<(), LedgerError> {
    if book.organisation != claimed.organisation {
        return Err(LedgerError::ScopeMismatch {
            expected: book
                .organisation
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default(),
            found: claimed
                .organisation
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{BookId, OrganisationId};

    #[test]
    fn an_entry_claiming_another_organisation_is_refused() {
        let with = |org: Option<&str>| LedgerScope {
            book: BookId::new("b").unwrap(),
            organisation: org.map(|one| OrganisationId::new(one).unwrap()),
        };
        assert!(check_organisation(&with(Some("o1")), &with(Some("o1"))).is_ok());
        assert!(check_organisation(&with(Some("o1")), &with(Some("o2"))).is_err());
        assert!(check_organisation(&with(Some("o1")), &with(None)).is_err());
    }
}

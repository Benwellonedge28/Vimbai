//! The scope a service reads for: a tenant, a Book in it, and what of that Book the caller may see. Equal Book ids in two tenants
//! are two Books, and nothing is inferred across a scope from equal text.

use vimbai_ledger_core::foundation::identifiers::BookId;
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_store::BookScope;

use crate::foundation::errors::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ServiceScope {
    pub tenant: String,
    pub book: BookId,
    /// Account numbers the caller may see; `None` is the whole Book.
    pub accounts: Option<Vec<String>>,
}

impl ServiceScope {
    pub fn book(tenant: &str, book: &str) -> Result<Self, ServiceError> {
        if tenant.trim().is_empty() {
            return Err(ServiceError::InvalidReference("an empty tenant".into()));
        }
        Ok(Self {
            tenant: tenant.to_owned(),
            book: BookId::new(book).map_err(ServiceError::from)?,
            accounts: None,
        })
    }

    /// The scope a store call is made in: the store's own words for the tenant (its user) and the Book.
    pub fn of_store(scope: &BookScope) -> Result<Self, ServiceError> {
        Self::book(&scope.user_id, &scope.book_id)
    }

    pub fn store(&self) -> BookScope {
        BookScope::new(&self.tenant, self.book.as_str())
    }

    /// The kernel's scope for the same Book.
    pub fn ledger(&self) -> LedgerScope {
        LedgerScope::book(self.book.clone())
    }

    /// Narrowed to some accounts. A narrowing can only take away.
    pub fn only(&self, accounts: &[&str]) -> Self {
        let wanted: Vec<String> = accounts.iter().map(|one| (*one).to_owned()).collect();
        let accounts = match &self.accounts {
            None => wanted,
            Some(allowed) => wanted
                .into_iter()
                .filter(|one| allowed.contains(one))
                .collect(),
        };
        Self {
            accounts: Some(accounts),
            ..self.clone()
        }
    }

    pub fn sees(&self, account: &str) -> bool {
        self.accounts
            .as_ref()
            .is_none_or(|allowed| allowed.iter().any(|one| one == account))
    }

    /// Another scope's record is refused, whatever it shares with this one.
    pub fn require(&self, other: &ServiceScope) -> Result<(), ServiceError> {
        if self.tenant == other.tenant && self.book == other.book {
            Ok(())
        } else {
            Err(ServiceError::OutOfScope)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_book_id_in_two_tenants_is_two_scopes() {
        let one = ServiceScope::book("tenant-a", "book-1").unwrap();
        let two = ServiceScope::book("tenant-b", "book-1").unwrap();
        assert_eq!(two.require(&one), Err(ServiceError::OutOfScope));
        let narrowed = one.only(&["1000"]).only(&["1000", "2000"]);
        assert!(
            narrowed.sees("1000") && !narrowed.sees("2000"),
            "a narrowing never widens"
        );
    }
}

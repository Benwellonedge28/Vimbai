//! A read guard: a permission counts for its own record scope at the current decision revision. A refusal shows no
//! details of the record refused.

use crate::errors::BookError;

pub fn guard(
    permission_scope: &str,
    permission_revision: u32,
    record_scope: &str,
    current_revision: u32,
) -> Result<(), BookError> {
    if permission_scope == record_scope && permission_revision == current_revision {
        Ok(())
    } else {
        Err(BookError::Unauthorized(
            crate::policies::security::refusal().into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_or_foreign_permission_is_refused_without_details() {
        assert!(guard("ledger", 4, "ledger", 4).is_ok());
        let refused = guard("ledger", 3, "ledger", 4).unwrap_err();
        assert!(!refused.message().contains("ledger"));
        assert!(guard("documents", 4, "ledger", 4).is_err());
    }
}

//! Access is for the exact Book asked for. Permission in one Book never reaches another, and a grant to read does not grant a write.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub scope: LedgerScope,
    pub access: Access,
}

pub fn check_grant(
    grant: &Grant,
    wanted_scope: &LedgerScope,
    wanted: Access,
) -> Result<(), LedgerError> {
    grant.scope.require(wanted_scope)?;
    if wanted == Access::Write && grant.access == Access::Read {
        return Err(LedgerError::ScopeMismatch {
            expected: "write".into(),
            found: "read".into(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn a_read_grant_in_one_book_writes_nowhere_and_reads_nowhere_else() {
        let grant = Grant {
            scope: scope("b1"),
            access: Access::Read,
        };
        assert!(check_grant(&grant, &scope("b1"), Access::Read).is_ok());
        assert!(check_grant(&grant, &scope("b1"), Access::Write).is_err());
        assert!(check_grant(&grant, &scope("b2"), Access::Read).is_err());
    }
}

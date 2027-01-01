//! A transaction owned by one Book applies all its entries or none. Entries in another Book's transaction are not made atomic with these
//! by being sent together.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_atomic_group(entries: &[Entry], applied: &[bool]) -> Result<bool, LedgerError> {
    let Some(first) = entries.first() else {
        return Ok(true);
    };
    for one in entries {
        first.scope.require(&one.scope)?;
    }
    let all = applied.iter().all(|done| *done);
    let none = applied.iter().all(|done| !*done);
    if applied.len() != entries.len() || !(all || none) {
        return Err(LedgerError::CoverageMismatch);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn half_applied_is_refused_and_two_books_are_not_one_group() {
        let make = |book: &str, id: &str| {
            entry(
                book,
                id,
                vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
            )
        };
        let group = [make("b", "e1"), make("b", "e2")];
        assert_eq!(check_atomic_group(&group, &[true, true]), Ok(true));
        assert_eq!(check_atomic_group(&group, &[false, false]), Ok(false));
        assert!(check_atomic_group(&group, &[true, false]).is_err());
        assert!(check_atomic_group(&[make("b", "e1"), make("c", "e2")], &[true, true]).is_err());
    }
}

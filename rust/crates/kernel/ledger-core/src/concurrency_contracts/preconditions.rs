//! At the moment of commit, every record the proposal depends on must be present and at the edition expected. A missing record is a
//! failed precondition, not a pass.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;

pub fn check_preconditions(
    expected: &BTreeMap<String, u64>,
    now: &BTreeMap<String, u64>,
) -> Result<(), LedgerError> {
    for (record, edition) in expected {
        match now.get(record) {
            Some(current) if current == edition => {}
            Some(_) => return Err(LedgerError::IncomparableCut),
            None => {
                return Err(LedgerError::UnknownOriginal {
                    entry: record.clone(),
                })
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_gone_at_commit_fails_the_precondition() {
        let expected = BTreeMap::from([("account:1000".to_owned(), 3)]);
        assert!(check_preconditions(&expected, &expected).is_ok());
        assert!(check_preconditions(&expected, &BTreeMap::new()).is_err());
        assert!(
            check_preconditions(&expected, &BTreeMap::from([("account:1000".to_owned(), 4)]))
                .is_err()
        );
    }
}

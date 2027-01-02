//! What a proposal expects of every record it depends on: each by identity and edition. The store applies the proposal only if every
//! record is still at that edition; equal values at another edition do not count.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;

pub fn check_expected(
    expected: &BTreeMap<String, StateEdition>,
    current: &BTreeMap<String, StateEdition>,
) -> Result<(), LedgerError> {
    for (record, edition) in expected {
        match current.get(record) {
            Some(now) if now == edition => {}
            _ => {
                return Err(LedgerError::ConflictingRepeat {
                    operation: record.clone(),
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
    fn one_record_moved_on_refuses_the_whole_proposal() {
        let expected = BTreeMap::from([
            ("account:1000".to_owned(), StateEdition(4)),
            ("period:2027-01".to_owned(), StateEdition(2)),
        ]);
        assert!(check_expected(&expected, &expected.clone()).is_ok());
        let mut moved = expected.clone();
        moved.insert("period:2027-01".into(), StateEdition(3));
        assert!(check_expected(&expected, &moved).is_err());
        assert!(check_expected(&expected, &BTreeMap::new()).is_err());
    }
}

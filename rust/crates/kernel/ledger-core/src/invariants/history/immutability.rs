//! A committed entry read again must be the entry committed. A record with the same identity and different facts is a substitute, and
//! is refused rather than shown.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_unchanged(committed: &Entry, read_now: &Entry) -> Result<(), LedgerError> {
    if committed.id != read_now.id {
        return Err(LedgerError::UnknownOriginal {
            entry: committed.id.to_string(),
        });
    }
    if committed != read_now {
        return Err(LedgerError::ChainBroken {
            sequence: 0,
            why: "the entry read is not the entry committed".to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn the_same_entry_with_a_changed_amount_is_refused() {
        let committed = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check_unchanged(&committed, &committed.clone()).is_ok());
        let changed = entry(
            "b",
            "e1",
            vec![line("1", "cash", "50", "0"), line("2", "sales", "0", "50")],
        );
        assert!(check_unchanged(&committed, &changed).is_err());
    }
}

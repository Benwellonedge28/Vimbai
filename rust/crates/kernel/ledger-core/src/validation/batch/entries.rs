//! Each entry in a batch is checked on its own, against its own source edition and Book. One entry passing says nothing about the others.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_each(
    entries: &[(Entry, u32)],
    current_editions: &[u32],
    check: impl Fn(&Entry) -> Result<(), LedgerError>,
) -> Vec<Result<(), LedgerError>> {
    entries
        .iter()
        .zip(current_editions)
        .map(|((entry, edition), current)| {
            if edition != current {
                Err(LedgerError::IncomparableCut)
            } else {
                check(entry)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::double_entry::check_double_entry;
    use crate::tests::{entry, line};

    #[test]
    fn each_member_is_judged_on_its_own_edition() {
        let good = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let results = check_each(&[(good.clone(), 1), (good, 1)], &[1, 2], check_double_entry);
        assert!(results[0].is_ok());
        assert!(results[1].is_err());
    }
}

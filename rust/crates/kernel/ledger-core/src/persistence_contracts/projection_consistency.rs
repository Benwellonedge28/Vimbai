//! A read model built from the ledger, such as a report table, may run ahead of or behind the ledger itself. An entry shown there but not
//! held in the ledger is not posted, whatever the read model says.

use std::collections::BTreeSet;

pub fn shown_but_not_held(read_model: &BTreeSet<String>, ledger: &BTreeSet<String>) -> Vec<String> {
    read_model.difference(ledger).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_only_the_report_shows_is_not_posted() {
        let report = BTreeSet::from(["e1".to_owned(), "e2".to_owned()]);
        let ledger = BTreeSet::from(["e1".to_owned()]);
        assert_eq!(shown_but_not_held(&report, &ledger), vec!["e2".to_owned()]);
    }
}

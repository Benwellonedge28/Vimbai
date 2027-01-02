//! Every account a line names is in the chart of the Book it posts to, at the chart edition given. An account is never found by its name.

use std::collections::BTreeSet;

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_accounts(chart: &BTreeSet<String>, entry: &Entry) -> Result<(), LedgerError> {
    match entry
        .lines
        .iter()
        .position(|one| !chart.contains(one.account.as_str()))
    {
        Some(at) => Err(LedgerError::Unreadable {
            what: "an account in this Book's chart",
            said: format!("line {}", at + 1),
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_line_on_an_account_outside_the_books_chart_is_refused() {
        let chart = BTreeSet::from(["cash".to_owned(), "sales".to_owned()]);
        let fine = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check_accounts(&chart, &fine).is_ok());
        let stray = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "Sales", "0", "5")],
        );
        assert!(check_accounts(&chart, &stray).is_err());
    }
}

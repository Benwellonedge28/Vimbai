//! Every line names its currency as three capital letters. A line with none is refused; no currency is assumed.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_currencies(entry: &Entry) -> Result<(), LedgerError> {
    match entry.lines.iter().position(|one| {
        one.currency.len() != 3 || !one.currency.chars().all(|c| c.is_ascii_uppercase())
    }) {
        Some(line) => Err(LedgerError::UnreadableCurrency { line }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_line_without_a_currency_is_not_given_one() {
        let mut bare = line("2", "sales", "0", "5");
        bare.currency = String::new();
        assert_eq!(
            check_currencies(&entry("b", "e", vec![line("1", "cash", "5", "0"), bare])),
            Err(LedgerError::UnreadableCurrency { line: 1 })
        );
    }
}

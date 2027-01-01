//! An account as a posting names it: its number in the Book's chart, at the chart's edition. A display name never stands in for the
//! number.

use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::AccountId;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountRef {
    pub account: AccountId,
    pub chart_edition: u64,
}

impl AccountRef {
    /// An account by its number; text with spaces is a display name and is refused.
    pub fn new(number: &str, chart_edition: u64) -> Result<Self, LedgerError> {
        if number.chars().any(char::is_whitespace) {
            return Err(LedgerError::Unreadable {
                what: "an account number, not its name",
                said: number.to_owned(),
            });
        }
        Ok(Self {
            account: AccountId::new(number)?,
            chart_edition,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_is_named_by_its_number_and_never_by_a_display_name() {
        assert!(AccountRef::new("1000", 3).is_ok());
        assert!(AccountRef::new("Cash at bank", 3).is_err());
        assert_ne!(
            AccountRef::new("1000", 3).unwrap(),
            AccountRef::new("1000", 4).unwrap()
        );
    }
}

//! Which money an amount is in: a three-letter ISO 4217 code and the edition of the code list it was read under. A symbol such as "$"
//! names several currencies and is refused; a code is never guessed from one.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyRef {
    code: String,
    edition: u32,
}

impl CurrencyRef {
    pub fn new(code: &str, edition: u32) -> Result<Self, LedgerError> {
        if code.len() == 3 && code.bytes().all(|one| one.is_ascii_uppercase()) {
            Ok(Self {
                code: code.to_owned(),
                edition,
            })
        } else {
            Err(LedgerError::Unreadable {
                what: "a three-letter currency code",
                said: code.to_owned(),
            })
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn edition(&self) -> u32 {
        self.edition
    }

    /// The same currency, whatever edition of the list each was read under.
    pub fn same_currency(&self, other: &Self) -> bool {
        self.code == other.code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_three_capital_letters_and_a_symbol_is_refused() {
        assert_eq!(CurrencyRef::new("USD", 1).unwrap().code(), "USD");
        for wrong in ["$", "usd", "US", "USDT", "", "R$"] {
            assert!(CurrencyRef::new(wrong, 1).is_err(), "{wrong}");
        }
        assert!(CurrencyRef::new("ZWG", 1)
            .unwrap()
            .same_currency(&CurrencyRef::new("ZWG", 2).unwrap()));
    }
}

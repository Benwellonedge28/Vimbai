//! The three digits ISO 4217 gives a currency.

use std::fmt;

use crate::CurrencyError;

/// Kept as a number and always written with three digits: `008`, never `8`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NumericCode(u16);

impl NumericCode {
    pub fn new(number: u16) -> Result<Self, CurrencyError> {
        if (1..=999).contains(&number) {
            Ok(Self(number))
        } else {
            Err(CurrencyError::InvalidIdentifier(number.to_string()))
        }
    }
}

impl NumericCode {
    pub fn number(self) -> u16 {
        self.0
    }
}

impl fmt::Display for NumericCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:03}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zeros_in_front_are_kept() {
        assert_eq!(NumericCode::new(8).expect("a code").to_string(), "008");
        assert!(NumericCode::new(0).is_err() && NumericCode::new(1000).is_err());
    }
}

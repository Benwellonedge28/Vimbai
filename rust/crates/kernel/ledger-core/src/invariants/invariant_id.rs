//! The name of one of the ledger's mandatory invariants, LC-001 to LC-050. A name outside that range is refused, so a test or a
//! diagnostic can never cite a rule the catalogue does not hold.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InvariantId(u8);

impl InvariantId {
    pub const FIRST: u8 = 1;
    pub const LAST: u8 = 50;

    pub fn new(number: u8) -> Result<Self, LedgerError> {
        if (Self::FIRST..=Self::LAST).contains(&number) {
            Ok(Self(number))
        } else {
            Err(LedgerError::Unreadable {
                what: "an invariant number",
                said: number.to_string(),
            })
        }
    }

    /// `LC-001` and so on.
    pub fn name(self) -> String {
        format!("LC-{:03}", self.0)
    }

    pub fn read(text: &str) -> Result<Self, LedgerError> {
        let refused = || LedgerError::Unreadable {
            what: "an invariant name",
            said: text.to_owned(),
        };
        let digits = text.strip_prefix("LC-").ok_or_else(refused)?;
        if digits.len() != 3 || !digits.bytes().all(|one| one.is_ascii_digit()) {
            return Err(refused());
        }
        Self::new(digits.parse().map_err(|_| refused())?)
    }

    pub fn number(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_fifty_catalogued_invariants_can_be_named() {
        assert_eq!(InvariantId::read("LC-001").unwrap().name(), "LC-001");
        assert_eq!(InvariantId::read("LC-050").unwrap().number(), 50);
        for wrong in ["LC-000", "LC-051", "LC-1", "lc-001", "LC-00a", ""] {
            assert!(InvariantId::read(wrong).is_err(), "{wrong}");
        }
    }
}

//! A party, by the reference its owner keeps for it, and its role.

use crate::ContractError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartyRole {
    Seller,
    Buyer,
    Lender,
    Borrower,
    Guarantor,
}

/// A party is a reference, such as a customer's identity in the Book. Its name is not held here, and a name shared by two parties
/// never makes them one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Party {
    pub role: PartyRole,
    pub reference: String,
}

impl Party {
    pub fn new(role: PartyRole, reference: &str) -> Result<Self, ContractError> {
        if reference.trim().is_empty() {
            return Err(ContractError::Definition(format!(
                "a {role:?} must be named"
            )));
        }
        Ok(Self {
            role,
            reference: reference.trim().to_owned(),
        })
    }
}

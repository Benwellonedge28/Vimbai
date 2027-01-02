//! An agreement, known by its owner and its own number together.

use std::fmt;

use crate::ContractError;

/// The owner, such as a Book, and the number the owner gave the agreement. Two owners may both have a contract C-1; they are two
/// contracts, and a label shared between them never merges them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContractId {
    owner: String,
    number: String,
}

impl ContractId {
    pub fn new(owner: &str, number: &str) -> Result<Self, ContractError> {
        let (owner, number) = (owner.trim(), number.trim());
        if owner.is_empty() || number.is_empty() || owner.contains('/') {
            return Err(ContractError::Unreadable {
                what: "an owner and a contract number",
                said: format!("{owner}/{number}"),
            });
        }
        Ok(Self {
            owner: owner.to_owned(),
            number: number.to_owned(),
        })
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn number(&self) -> &str {
        &self.number
    }
}

impl fmt::Display for ContractId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.number)
    }
}

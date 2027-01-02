//! One revision of an agreement's terms, counted from 1.

use std::fmt;

use crate::identity::ContractId;
use crate::ContractError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContractRevisionId {
    contract: ContractId,
    revision: u32,
}

impl ContractRevisionId {
    pub fn new(contract: ContractId, revision: u32) -> Result<Self, ContractError> {
        if revision == 0 {
            return Err(ContractError::Definition(
                "revisions are counted from 1".to_owned(),
            ));
        }
        Ok(Self { contract, revision })
    }

    pub fn contract(&self) -> &ContractId {
        &self.contract
    }

    pub fn revision(&self) -> u32 {
        self.revision
    }
}

impl fmt::Display for ContractRevisionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.contract, self.revision)
    }
}

//! The terms of a sale paid over time: the parties, the price, the instalments and whose law governs it.

use vimbai_jurisdiction::identity::JurisdictionId;

use crate::consideration::MonetaryConsideration;
use crate::parties::{Party, PartyRole};
use crate::payment_terms::InstalmentPlan;
use crate::ContractError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaleTerms {
    pub parties: Vec<Party>,
    pub price: MonetaryConsideration,
    pub plan: InstalmentPlan,
    /// The place whose law the parties chose, when they chose one. None is ever assumed.
    pub governing_law: Option<JurisdictionId>,
    pub description: String,
}

impl SaleTerms {
    /// A sale has one seller and one buyer, who are not the same party.
    pub fn check(self) -> Result<Self, ContractError> {
        let named = |role| {
            self.parties
                .iter()
                .filter(|one| one.role == role)
                .collect::<Vec<_>>()
        };
        let (sellers, buyers) = (named(PartyRole::Seller), named(PartyRole::Buyer));
        if sellers.len() != 1 || buyers.len() != 1 {
            return Err(ContractError::Definition(
                "a sale has one seller and one buyer".to_owned(),
            ));
        }
        if sellers[0].reference == buyers[0].reference {
            return Err(ContractError::Definition(
                "the seller and the buyer are not the same party".to_owned(),
            ));
        }
        if self.description.trim().is_empty() {
            return Err(ContractError::Definition("say what is sold".to_owned()));
        }
        Ok(self)
    }
}

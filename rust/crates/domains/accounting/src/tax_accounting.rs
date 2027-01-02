//! Tax accounting: applies the rules and filing facts that Taxation owns, scoped to the Book. It defines no rates and gives
//! no regulatory advice. A calculation, a filing the authority accepted, a verified settlement and the ledger's application
//! are four separate facts, and an early one is never promoted to a later one.

pub mod disclosures;
pub mod income_tax;
pub mod indirect_tax;
pub mod recognition;
pub mod reconciliation;
pub mod recoverability;
pub mod tax_accounts;
pub mod tax_classification;
pub mod tax_ledger;
pub mod withholding;

/// How far a tax amount has been proven.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Calculated,
    Filed,
    SettlementVerified,
    Applied,
}

/// The grades a set of evidence supports, each on its own; a provider's observation of the same amount proves nothing
/// more than it is.
pub fn grades(
    calculated: bool,
    authority_accepted: bool,
    settlement_verified: bool,
    applied: bool,
) -> Vec<Grade> {
    [
        (calculated, Grade::Calculated),
        (authority_accepted, Grade::Filed),
        (settlement_verified, Grade::SettlementVerified),
        (applied, Grade::Applied),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .map(|(_, grade)| grade)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calculation_and_an_observation_are_not_a_filing() {
        assert_eq!(grades(true, false, false, false), vec![Grade::Calculated]);
        assert_eq!(grades(true, true, true, true).len(), 4);
    }
}

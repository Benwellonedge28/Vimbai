//! Bank adjustments: a correction is proposed only for a deviation that has been explained, such as a bank fee. Matching
//! never posts the fee or interest by itself; the proposal goes through the ledger.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Proposal {
    pub reason: String,
    pub amount: Money,
    pub posted: bool,
}

pub fn propose(difference: &Money, explanation: Option<&str>) -> Result<Proposal, String> {
    let reason = explanation.ok_or("The difference is not explained, so nothing is proposed.")?;
    Ok(Proposal {
        reason: reason.into(),
        amount: difference.clone(),
        posted: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_explained_difference_is_a_proposal_not_a_posting() {
        let proposal = propose(&Money::parse("3").unwrap(), Some("monthly fee")).unwrap();
        assert!(!proposal.posted);
        assert!(propose(&Money::parse("3").unwrap(), None).is_err());
    }
}

//! A record of an allocation: the whole, the parts, the residual and the policy edition. The record is checked to add up; recording it is
//! not making it.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::monetary::allocation::residuals::residual;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllocationEvidence {
    pub whole: Money,
    pub parts: Vec<Money>,
    pub residual: Money,
    pub policy_edition: u32,
}

impl AllocationEvidence {
    /// The record, if the parts and the stated residual make the whole exactly (LC-018).
    pub fn new(
        whole: Money,
        parts: Vec<Money>,
        stated_residual: Money,
        policy_edition: u32,
    ) -> Result<Self, LedgerError> {
        if residual(&whole, &parts) != stated_residual {
            return Err(LedgerError::CoverageMismatch);
        }
        Ok(Self {
            whole,
            parts,
            residual: stated_residual,
            policy_edition,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_allocation_is_recorded_only_when_its_parts_and_residual_make_the_whole() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert!(AllocationEvidence::new(
            m("100"),
            vec![m("33.33"), m("33.33"), m("33.33")],
            m("0.01"),
            1
        )
        .is_ok());
        assert!(AllocationEvidence::new(
            m("100"),
            vec![m("33.33"), m("33.33"), m("33.33")],
            m("0"),
            1
        )
        .is_err());
    }
}

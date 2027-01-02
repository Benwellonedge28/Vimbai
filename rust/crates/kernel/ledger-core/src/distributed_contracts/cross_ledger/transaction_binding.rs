//! A transfer between ledgers is one transaction with one identity, and each side names it. Two sides with the same amount but different
//! transaction ids are not the same transfer.

use crate::distributed_contracts::cross_ledger::participant_reference::Participant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrossLedgerTransaction {
    pub id: String,
    pub sides: Vec<(String, Participant)>,
}

impl CrossLedgerTransaction {
    /// Every side names this transaction.
    pub fn bound(&self) -> bool {
        !self.sides.is_empty() && self.sides.iter().all(|(named, _)| *named == self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_naming_another_transfer_breaks_the_binding() {
        let side = |tx: &str, ledger: &str| {
            (
                tx.to_owned(),
                Participant {
                    ledger: ledger.into(),
                    entry: "e".into(),
                },
            )
        };
        assert!(CrossLedgerTransaction {
            id: "t1".into(),
            sides: vec![side("t1", "b1"), side("t1", "b2")]
        }
        .bound());
        assert!(!CrossLedgerTransaction {
            id: "t1".into(),
            sides: vec![side("t1", "b1"), side("t2", "b2")]
        }
        .bound());
    }
}

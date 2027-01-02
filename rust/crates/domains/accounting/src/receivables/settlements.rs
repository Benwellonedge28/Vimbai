//! Settlements: the bank or provider evidence, the allocation record and the durable ledger effect each come from their own
//! source with their own version. Evidence that only shares an amount with an invoice does not change what is due.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Settlement {
    pub bank_evidence: Option<String>,
    pub allocation: Option<String>,
    pub ledger_effect: Option<String>,
}

pub fn changes_due(settlement: &Settlement) -> bool {
    settlement.allocation.is_some() && settlement.ledger_effect.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_amounts_are_not_an_allocation() {
        assert!(!changes_due(&Settlement {
            bank_evidence: Some("stmt-4".into()),
            ..Settlement::default()
        }));
        assert!(changes_due(&Settlement {
            bank_evidence: Some("stmt-4".into()),
            allocation: Some("al-1".into()),
            ledger_effect: Some("e-1".into())
        }));
    }
}

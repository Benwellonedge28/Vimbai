//! An accounting transaction binds three distinct things by one correlation id: the decision, the candidate effect, and
//! the durable receipt. Having one never implies the others.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Transaction {
    pub correlation: String,
    pub decision: Option<String>,
    pub candidate: Option<String>,
    pub receipt: Option<String>,
}

impl Transaction {
    pub fn durable(&self) -> bool {
        self.decision.is_some() && self.candidate.is_some() && self.receipt.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_and_candidate_without_a_receipt_are_not_durable() {
        let mut transaction = Transaction {
            correlation: "c".into(),
            decision: Some("d".into()),
            candidate: Some("k".into()),
            receipt: None,
        };
        assert!(!transaction.durable());
        transaction.receipt = Some("r".into());
        assert!(transaction.durable());
    }
}

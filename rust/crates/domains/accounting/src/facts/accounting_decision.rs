//! What accounting decided about a fact: recognised, excluded, pending or refused, tied to the exact fact edition and
//! the policy edition it was decided under. A decision is not a posting.

/// The outcome of deciding a fact's treatment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Disposition {
    Recognised { treatment: String },
    Excluded { reason: String },
    Pending { missing: Vec<String> },
    Refused { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountingDecision {
    pub fact_id: String,
    pub fact_edition: u32,
    pub policy_edition: String,
    pub decided_on: String,
    pub disposition: Disposition,
}

impl AccountingDecision {
    /// A decision holds only for the fact edition and policy edition it names.
    pub fn applies_to(&self, fact_id: &str, fact_edition: u32, policy_edition: &str) -> bool {
        self.fact_id == fact_id
            && self.fact_edition == fact_edition
            && self.policy_edition == policy_edition
    }

    pub fn is_recognised(&self) -> bool {
        matches!(self.disposition, Disposition::Recognised { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_is_tied_to_its_editions() {
        let decision = AccountingDecision {
            fact_id: "f".into(),
            fact_edition: 1,
            policy_edition: "p1".into(),
            decided_on: "2027-01-02".into(),
            disposition: Disposition::Recognised {
                treatment: "revenue".into(),
            },
        };
        assert!(decision.applies_to("f", 1, "p1"));
        assert!(!decision.applies_to("f", 2, "p1"));
        assert!(!decision.applies_to("f", 1, "p2"));
        assert!(decision.is_recognised());
    }
}

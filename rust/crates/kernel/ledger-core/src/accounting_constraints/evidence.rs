//! What Accounting must hand the kernel with a policy decision: the policy edition, the source record and edition it was made on, the
//! facts it needed, and the treatment chosen. A decision missing a needed fact is incomplete and is not accepted.

use std::collections::BTreeMap;

use crate::accounting_constraints::policy_reference::PolicyRef;
use crate::foundation::errors::LedgerError;
use crate::model::source_reference::SourceRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyDecision {
    pub policy: PolicyRef,
    pub source: SourceRef,
    pub needed: Vec<String>,
    pub facts: BTreeMap<String, String>,
    pub treatment: String,
}

impl PolicyDecision {
    pub fn check_complete(&self) -> Result<(), LedgerError> {
        if self.treatment.trim().is_empty() {
            return Err(LedgerError::Unreadable {
                what: "a chosen treatment",
                said: String::new(),
            });
        }
        match self
            .needed
            .iter()
            .find(|one| !self.facts.contains_key(*one))
        {
            Some(missing) => Err(LedgerError::UnknownOriginal {
                entry: missing.clone(),
            }),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_without_a_fact_it_needed_is_incomplete() {
        let mut decision = PolicyDecision {
            policy: PolicyRef::new("revenue", 2).unwrap(),
            source: SourceRef {
                namespace: "invoicing".into(),
                reference: "INV-1".into(),
                version: 1,
            },
            needed: vec!["delivered_on".into()],
            facts: BTreeMap::new(),
            treatment: "recognise".into(),
        };
        assert!(decision.check_complete().is_err());
        decision
            .facts
            .insert("delivered_on".into(), "2027-01-05".into());
        assert!(decision.check_complete().is_ok());
    }
}

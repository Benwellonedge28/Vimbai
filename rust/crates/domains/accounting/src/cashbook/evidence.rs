//! Cash evidence: the authorised source item, the provider's status, the clearing reconciliation and the durable journal
//! proof are kept as four separate things.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CashEvidence {
    pub source_item: Option<String>,
    pub provider_status: Option<String>,
    pub cleared_in: Option<String>,
    pub journal: Option<String>,
}

pub fn posted(evidence: &CashEvidence) -> bool {
    evidence.journal.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_provider_status_is_not_a_journal() {
        assert!(!posted(&CashEvidence {
            provider_status: Some("succeeded".into()),
            ..CashEvidence::default()
        }));
        assert!(posted(&CashEvidence {
            journal: Some("je-3".into()),
            ..CashEvidence::default()
        }));
    }
}

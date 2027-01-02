//! Finality (DISTRIBUTED-FINALITY): a local proposal, a synchronised fact, a committed posting and a certified
//! statement are distinct. Hearing that a sync arrived never proves the ledger committed anything.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Finality {
    Proposed,
    Synchronised,
    Committed,
    Certified,
}

/// The evidence held for one piece of work.
#[derive(Clone, Debug, Default)]
pub struct Evidence {
    pub sync_acknowledged: bool,
    pub ledger_receipt: Option<String>,
    pub certification: Option<String>,
}

pub fn finality(evidence: &Evidence) -> Finality {
    match (&evidence.ledger_receipt, &evidence.certification) {
        (Some(_), Some(_)) => Finality::Certified,
        (Some(_), None) => Finality::Committed,
        (None, _) if evidence.sync_acknowledged => Finality::Synchronised,
        (None, _) => Finality::Proposed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sync_acknowledgement_is_not_a_commitment() {
        assert_eq!(
            finality(&Evidence {
                sync_acknowledged: true,
                ..Evidence::default()
            }),
            Finality::Synchronised
        );
        assert_eq!(
            finality(&Evidence {
                sync_acknowledged: true,
                certification: Some("c".into()),
                ledger_receipt: None
            }),
            Finality::Synchronised
        );
        assert_eq!(
            finality(&Evidence {
                ledger_receipt: Some("r".into()),
                ..Evidence::default()
            }),
            Finality::Committed
        );
    }
}

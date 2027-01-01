//! A request as it arrives: the operation, its Book, its source, the edition it expects and the entry. Anything left out stays left out;
//! the envelope never fills in a default.

use crate::foundation::identifiers::OperationId;
use crate::foundation::scope::LedgerScope;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub operation: OperationId,
    pub scope: LedgerScope,
    pub source: String,
    pub expected_edition: Option<u64>,
    pub entry: Entry,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line, scope};

    #[test]
    fn a_missing_expected_edition_stays_missing() {
        let sent = Envelope {
            operation: OperationId::new("op").unwrap(),
            scope: scope("b"),
            source: "X".into(),
            expected_edition: None,
            entry: entry(
                "b",
                "e",
                vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
            ),
        };
        let copy = sent.clone();
        assert_eq!(copy.source, "X");
        assert_eq!(copy.expected_edition, None);
    }
}

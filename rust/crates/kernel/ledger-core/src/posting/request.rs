//! A posting request as proposed: the operation, its Book, the exact content digest, the policies it relies on and the editions it
//! expects. It is a proposal; nothing in it says it was posted.

use std::collections::BTreeMap;

use crate::foundation::identifiers::OperationId;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingRequest {
    pub operation: OperationId,
    pub scope: LedgerScope,
    pub content: Digest,
    pub policies: Vec<(String, u32)>,
    pub expects: BTreeMap<String, u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, entry, line, scope};
    use crate::transaction::idempotency::duplicate_equivalence::content_digest;

    #[test]
    fn a_request_pins_the_exact_content_it_proposes() {
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let asked = PostingRequest {
            operation: OperationId::new("op").unwrap(),
            scope: scope("b"),
            content: content_digest(&one, &mut budget()).unwrap(),
            policies: vec![("revenue".into(), 3)],
            expects: BTreeMap::from([("period:2027-01".into(), 4)]),
        };
        let other = entry(
            "b",
            "e",
            vec![line("1", "cash", "6", "0"), line("2", "sales", "0", "6")],
        );
        assert_ne!(
            asked.content,
            content_digest(&other, &mut budget()).unwrap()
        );
    }
}

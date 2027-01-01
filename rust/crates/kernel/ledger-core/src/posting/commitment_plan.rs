//! The last thing the ledger kernel produces before storage: what to write and what must still be true when it is written. It is made
//! only from a validated intent, its fields cannot be set from outside, and it is not a receipt.

use std::collections::BTreeMap;

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::{EntryId, OperationId};
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;
use crate::posting::validated_intent::ValidatedIntent;
use crate::transaction::idempotency::duplicate_equivalence::content_digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitmentPlan {
    operation: OperationId,
    payload: Digest,
    scope: LedgerScope,
    entry: Entry,
    expected_head: Digest,
    sequence: u64,
    commitment: Digest,
    expected: BTreeMap<String, u64>,
    reverses: Option<EntryId>,
    format: FormatVersion,
}

impl CommitmentPlan {
    pub fn operation(&self) -> &OperationId {
        &self.operation
    }
    pub fn payload(&self) -> &Digest {
        &self.payload
    }
    pub fn scope(&self) -> &LedgerScope {
        &self.scope
    }
    pub fn entry(&self) -> &Entry {
        &self.entry
    }
    pub fn expected_head(&self) -> &Digest {
        &self.expected_head
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn commitment(&self) -> &Digest {
        &self.commitment
    }
    pub fn expected(&self) -> &BTreeMap<String, u64> {
        &self.expected
    }
    pub fn reverses(&self) -> Option<&EntryId> {
        self.reverses.as_ref()
    }
    pub fn format(&self) -> FormatVersion {
        self.format
    }
}

/// The plan for a validated intent, with every fact read while validating and the edition it was read at.
pub fn prepare(
    validated: &ValidatedIntent,
    expected: BTreeMap<String, u64>,
    budget: &mut WorkBudget,
) -> Result<CommitmentPlan, LedgerError> {
    let entry = validated.entry().clone();
    let committed = validated.commitment();
    Ok(CommitmentPlan {
        operation: entry.operation.clone(),
        payload: content_digest(&entry, budget)?,
        scope: entry.scope.clone(),
        expected_head: committed.predecessor,
        sequence: committed.sequence,
        commitment: committed.digest,
        reverses: entry.reverses.clone(),
        format: FormatVersion::One,
        expected,
        entry,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::posting::validated_intent::{validate_posting, PostingOutcome};
    use crate::tests::{budget, entry, line, scope};

    fn plan_for(amount: &str) -> CommitmentPlan {
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let one = entry(
            "b",
            "e1",
            vec![
                line("1", "cash", amount, "0"),
                line("2", "sales", "0", amount),
            ],
        );
        let PostingOutcome::Post(validated) =
            validate_posting(&scope("b"), one, &[], start, &mut budget()).unwrap()
        else {
            panic!("not posted")
        };
        prepare(
            &validated,
            BTreeMap::from([("period:2027-01".to_owned(), 4)]),
            &mut budget(),
        )
        .unwrap()
    }

    #[test]
    fn the_same_inputs_give_the_same_plan_and_another_amount_another_payload() {
        let plan = plan_for("10");
        assert_eq!(plan, plan_for("10"));
        assert_ne!(plan.payload(), plan_for("11").payload());
        assert_eq!(plan.sequence(), 1);
        assert_eq!(plan.expected()["period:2027-01"], 4);
    }
}

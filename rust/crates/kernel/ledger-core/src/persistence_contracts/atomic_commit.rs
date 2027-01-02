//! What a store must write in one transaction for a plan: every entry in it and the operation's result. A store that reports some of
//! them written has not committed the plan.

use crate::posting::commitment_plan::CommitmentPlan;

#[derive(Debug, PartialEq, Eq)]
pub enum CommitState {
    Whole,
    Partial,
    Nothing,
}

/// `written` is the entries the store reports written for this operation.
pub fn commit_state(
    plan: &CommitmentPlan,
    written: &[String],
    result_written: bool,
) -> CommitState {
    let entry_written = written.iter().any(|one| one == plan.entry().id.as_str());
    match (entry_written, result_written) {
        (true, true) => CommitState::Whole,
        (false, false) => CommitState::Nothing,
        _ => CommitState::Partial,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::posting::commitment_plan::prepare;
    use crate::posting::validated_intent::{validate_posting, PostingOutcome};
    use crate::tests::{budget, entry, line, scope};
    use std::collections::BTreeMap;

    #[test]
    fn an_entry_written_without_its_result_is_a_partial_commit() {
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let PostingOutcome::Post(validated) =
            validate_posting(&scope("b"), one, &[], start, &mut budget()).unwrap()
        else {
            panic!()
        };
        let plan = prepare(&validated, BTreeMap::new(), &mut budget()).unwrap();
        assert_eq!(
            commit_state(&plan, &["e1".into()], false),
            CommitState::Partial
        );
        assert_eq!(
            commit_state(&plan, &["e1".into()], true),
            CommitState::Whole
        );
        assert_eq!(commit_state(&plan, &[], false), CommitState::Nothing);
    }
}

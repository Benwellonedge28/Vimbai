//! A plan is marked committed only when the store's read-back shows the entry under the plan's commitment, at the plan's place, bound to
//! the plan's operation.

use crate::integrity::digest::Digest;
use crate::posting::commitment_plan::CommitmentPlan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadBack {
    pub operation: String,
    pub sequence: u64,
    pub commitment: Digest,
}

pub fn committed(plan: &CommitmentPlan, read_back: Option<&ReadBack>) -> bool {
    read_back.is_some_and(|one| {
        one.operation == plan.operation().as_str()
            && one.sequence == plan.sequence()
            && one.commitment == *plan.commitment()
    })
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
    fn a_read_back_at_another_place_does_not_confirm_the_plan() {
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
        let back = ReadBack {
            operation: plan.operation().to_string(),
            sequence: plan.sequence(),
            commitment: *plan.commitment(),
        };
        assert!(committed(&plan, Some(&back)));
        assert!(!committed(
            &plan,
            Some(&ReadBack {
                sequence: 2,
                ..back.clone()
            })
        ));
        assert!(!committed(&plan, None));
    }
}

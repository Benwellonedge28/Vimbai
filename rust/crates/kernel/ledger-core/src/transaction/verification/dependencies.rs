//! A transaction that depended on others is checked against what became of them. A dependency with no known outcome stays unknown; it
//! is never taken as done.

use std::collections::BTreeMap;

use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub enum DependencyState {
    AllCommitted,
    Failed(Vec<String>),
    Unknown(Vec<String>),
}

pub fn dependency_state(needs: &[String], outcomes: &BTreeMap<String, Outcome>) -> DependencyState {
    let failed: Vec<String> = needs
        .iter()
        .filter(|one| {
            matches!(
                outcomes.get(*one),
                Some(Outcome::Rejected { .. } | Outcome::VerifiedNotApplied)
            )
        })
        .cloned()
        .collect();
    if !failed.is_empty() {
        return DependencyState::Failed(failed);
    }
    let unknown: Vec<String> = needs
        .iter()
        .filter(|one| !matches!(outcomes.get(*one), Some(Outcome::VerifiedCommitted { .. })))
        .cloned()
        .collect();
    if unknown.is_empty() {
        DependencyState::AllCommitted
    } else {
        DependencyState::Unknown(unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dependency_with_no_answer_is_unknown_not_done() {
        let done = BTreeMap::from([(
            "t1".to_owned(),
            Outcome::VerifiedCommitted {
                receipt: "r".into(),
            },
        )]);
        assert_eq!(
            dependency_state(&["t1".into()], &done),
            DependencyState::AllCommitted
        );
        assert_eq!(
            dependency_state(&["t1".into(), "t2".into()], &done),
            DependencyState::Unknown(vec!["t2".into()])
        );
        let mut refused = done.clone();
        refused.insert("t2".into(), Outcome::Rejected { code: "x".into() });
        assert_eq!(
            dependency_state(&["t1".into(), "t2".into()], &refused),
            DependencyState::Failed(vec!["t2".into()])
        );
    }
}

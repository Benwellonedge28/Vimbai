//! A group's outcome is known only when the outcome of every member is. Seeing some members committed says nothing about the group.

use std::collections::BTreeMap;

use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub enum GroupOutcome {
    AllCommitted,
    NoneApplied,
    Partial,
    NotAllSeen(Vec<String>),
}

pub fn group_outcome(members: &[String], seen: &BTreeMap<String, Outcome>) -> GroupOutcome {
    let unseen: Vec<String> = members
        .iter()
        .filter(|one| !seen.contains_key(*one))
        .cloned()
        .collect();
    if !unseen.is_empty() {
        return GroupOutcome::NotAllSeen(unseen);
    }
    let committed = members
        .iter()
        .filter(|one| matches!(seen[*one], Outcome::VerifiedCommitted { .. }))
        .count();
    match committed {
        0 if members.iter().all(|one| {
            matches!(
                seen[one],
                Outcome::VerifiedNotApplied | Outcome::Rejected { .. }
            )
        }) =>
        {
            GroupOutcome::NoneApplied
        }
        n if n == members.len() => GroupOutcome::AllCommitted,
        _ => GroupOutcome::Partial,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_committed_member_of_two_says_nothing_until_the_other_is_seen() {
        let done = Outcome::VerifiedCommitted {
            receipt: "r".into(),
        };
        let members = vec!["e1".to_owned(), "e2".to_owned()];
        let mut seen = BTreeMap::from([("e1".to_owned(), done.clone())]);
        assert_eq!(
            group_outcome(&members, &seen),
            GroupOutcome::NotAllSeen(vec!["e2".into()])
        );
        seen.insert("e2".into(), done);
        assert_eq!(group_outcome(&members, &seen), GroupOutcome::AllCommitted);
        seen.insert("e2".into(), Outcome::Unknown);
        assert_eq!(group_outcome(&members, &seen), GroupOutcome::Partial);
    }
}

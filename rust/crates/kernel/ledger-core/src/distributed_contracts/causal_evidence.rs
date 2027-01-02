//! What a record says came before it. Where every named predecessor is held, its place is known; where one is missing, how complete the
//! view is cannot be said, and it is reported that way.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum Coverage {
    Complete,
    Indeterminate { missing: Vec<String> },
}

pub fn coverage(predecessors: &[String], held: &BTreeSet<String>) -> Coverage {
    let missing: Vec<String> = predecessors
        .iter()
        .filter(|one| !held.contains(*one))
        .cloned()
        .collect();
    if missing.is_empty() {
        Coverage::Complete
    } else {
        Coverage::Indeterminate { missing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_predecessor_leaves_coverage_undetermined() {
        let held = BTreeSet::from(["a".to_owned()]);
        assert_eq!(coverage(&["a".into()], &held), Coverage::Complete);
        assert_eq!(
            coverage(&["a".into(), "b".into()], &held),
            Coverage::Indeterminate {
                missing: vec!["b".into()]
            }
        );
    }
}

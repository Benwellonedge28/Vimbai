//! Resolving two records of the same policy. The same record twice is a duplicate; two different records at one edition
//! are divergent, and both are kept until someone approves which stands. A copy missing a record does not mean it was
//! deleted.

use super::PolicyRecord;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Comparison {
    Duplicate,
    Divergent,
    Different,
}

pub fn compare(one: &PolicyRecord, other: &PolicyRecord) -> Comparison {
    if one == other {
        Comparison::Duplicate
    } else if one.category == other.category
        && one.binding == other.binding
        && one.edition == other.edition
    {
        Comparison::Divergent
    } else {
        Comparison::Different
    }
}

/// The records to keep after merging two views. Duplicates collapse; divergent records are all kept.
pub fn merge(left: &[PolicyRecord], right: &[PolicyRecord]) -> Vec<PolicyRecord> {
    let mut kept = left.to_vec();
    for record in right {
        if !kept.contains(record) {
            kept.push(record.clone());
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::{record, Category};

    #[test]
    fn divergent_records_are_both_kept() {
        let one = record(Category::Sharing, Stage::Applied, true);
        let other = PolicyRecord {
            policy: "members-only".into(),
            ..one.clone()
        };
        assert_eq!(compare(&one, &one.clone()), Comparison::Duplicate);
        assert_eq!(compare(&one, &other), Comparison::Divergent);
        assert_eq!(
            merge(std::slice::from_ref(&one), &[one.clone(), other]).len(),
            2
        );
        assert_eq!(merge(std::slice::from_ref(&one), &[]).len(), 1);
    }
}

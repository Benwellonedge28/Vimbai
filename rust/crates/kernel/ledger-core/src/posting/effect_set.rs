//! The effects a posting must apply together: every member named, with what each depends on. A member that cannot be found is reported
//! missing; it is never dropped from the set.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum SetState {
    Complete,
    Missing(Vec<String>),
}

pub fn set_state(required: &[String], available: &BTreeSet<String>) -> SetState {
    let missing: Vec<String> = required
        .iter()
        .filter(|one| !available.contains(*one))
        .cloned()
        .collect();
    if missing.is_empty() {
        SetState::Complete
    } else {
        SetState::Missing(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_with_a_member_missing_is_not_applied_in_part() {
        let have = BTreeSet::from(["e1".to_owned()]);
        assert_eq!(set_state(&["e1".into()], &have), SetState::Complete);
        assert_eq!(
            set_state(&["e1".into(), "e2".into()], &have),
            SetState::Missing(vec!["e2".into()])
        );
    }
}

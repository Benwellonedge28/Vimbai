//! Approval of a reconciliation: tied to the exact matching set, the cut and the exceptions left. If any of them changes,
//! the approval is stale.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub matching_set: String,
    pub cut: String,
    pub open_exceptions: usize,
}

pub fn still_valid(
    approval: &Approval,
    matching_set: &str,
    cut: &str,
    open_exceptions: usize,
) -> bool {
    approval.matching_set == matching_set
        && approval.cut == cut
        && approval.open_exceptions == open_exceptions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_revision_makes_the_approval_stale() {
        let approval = Approval {
            matching_set: "m-3".into(),
            cut: "2027-01-31".into(),
            open_exceptions: 1,
        };
        assert!(still_valid(&approval, "m-3", "2027-01-31", 1));
        assert!(!still_valid(&approval, "m-4", "2027-01-31", 1));
        assert!(!still_valid(&approval, "m-3", "2027-01-31", 0));
    }
}
